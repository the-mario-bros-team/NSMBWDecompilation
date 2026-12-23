//! `dWmCameraMove_c`: the eased camera movement state the map cameras embed, 3
//! functions.
//!
//! Start at [`compute_camera_velocity_80c509b0`] (its first function). The fields are typed by the
//! [`DWmCameraMove`] view of guest memory
//! (`layouts/worldmap/dWmCameraMove_c.json`); engine calls are named in
//! [`super::engine`].
//!
//! Moved here by the file layout pass (docs/LAYOUT.md); helpers shared with the
//! old files are `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;
use crate::game::layouts::WmWordCell;
use crate::game::layouts::{DWmCameraMove};


/// Computes the frame velocity, the travel vector and its length.
///
/// The helper `0x80160AE0` is called with three floats from `+0x2C/+0x30/+0x34`
/// and the two pointers `+0x0C` and `+0x00`. The three deltas between the new
/// and previous `+0x0C/+0x10/+0x14` triple are stored at `+0x18/+0x1C/+0x20`.
/// The travel vector (current `+0x0C/+0x10/+0x14` minus base `+0x00/+0x04/
/// +0x08`) is measured with `0x801C14C0`; when the length is at most
/// `+0x24 * +0x38` the valid byte at `+0x28` is cleared.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c509b0`, address `0x80C509B0`, size 232 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c509b0_FUN_80c509b0.c`.
///
/// # Arguments
/// * `object` - sub-object with a base triple at `+0x00`, a current triple at
///   `+0x0C`, a delta triple at `+0x18`, the factors at `+0x24/+0x38` and the
///   valid byte `+0x28`.
///
/// # Side effects
/// Three velocity writes and one optional byte clear.
///
/// # Safety
/// `object..object+0x3C` must be readable and writable as described.
///
/// # Confidence
/// medium - the stores and the comparison are literal; `0x80160AE0` and
/// `0x801C14C0` are unresolved helpers whose roles are inferred from their
/// argument shapes.
pub unsafe fn compute_camera_velocity_80c509b0(object: usize) {
    let camera_move = DWmCameraMove::at(object);
    let previous_x = camera_move.unk_c();
    let previous_y = camera_move.unk_10();
    let previous_z = camera_move.unk_14();

    call_fff_uu(
        0x8016_0AE0,
        camera_move.unk_2c() as f64,
        camera_move.unk_30() as f64,
        camera_move.unk_34() as f64,
        (object + 0x0C) as u32,
        object as u32,
    );

    let delta_x = camera_move.unk_c() - previous_x;
    let delta_y = camera_move.unk_10() - previous_y;
    let delta_z = camera_move.unk_14() - previous_z;

    let travel = crate::platform::GuestLocal::new( [
        camera_move.unk_c() - camera_move.unk_0(),
        camera_move.unk_10() - camera_move.unk_4(),
        camera_move.unk_14() - camera_move.unk_8(),
    ]);

    camera_move.set_unk_18(delta_x);
    camera_move.set_unk_1c(delta_y);
    camera_move.set_unk_20(delta_z);

    let length = call_f32_1(0x801C_14C0, travel.as_ptr() as u32) as f64;
    let limit = (camera_move.unk_24() * camera_move.unk_38()) as f64;
    // observed 0x80C50A68..0x80C50A80: `cror 2,1,2` sets CR0.EQ = (limit >=
    // length); `rlwinm ...3,31,31` extracts that EQ and the `rc` + `beq` skips
    // the store when it is zero, i.e. when limit < length (or unordered).
    if length <= limit {
        camera_move.set_unk_28(0);
    }
}

/// Initialises the `+0x7C` flash block once.
///
/// The block is only written while its `+0x29` guard byte is clear. The first
/// six words, the ninth word and the four `f32` parameters at `+0x2C..+0x38`
/// are stored, then the guard is set.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c508f0`, address `0x80C508F0`, size 108 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c508f0_FUN_80c508f0.c`.
///
/// # Arguments
/// * `a`, `b`, `c`, `d` - the four flash parameters.
/// * `block` - destination block with the guard byte at `+0x29`.
///
/// # Side effects
/// Up to eleven word stores and one byte store on the first call.
///
/// # Safety
/// `block + 0x38` must be writable.
///
/// # Confidence
/// high - the guard and every index are literal.
pub unsafe fn init_camera_move_params_80c508f0(a: f64, b: f64, c: f64, d: f64, block: usize) {
    let camera_move = DWmCameraMove::at(block);
    if camera_move.unk_29() == 0 {
        let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
        for index in [0usize, 1, 2, 3, 4, 5, 9] {
            WmWordCell::at(block + DWmCameraMove::OFFSET_UNK_0 + index * 4).set_value(zero);
        }
        camera_move.set_unk_2c(a as f32);
        camera_move.set_unk_30(b as f32);
        camera_move.set_unk_34(c as f32);
        camera_move.set_unk_38(d as f32);
        camera_move.set_unk_29(1);
    }
}

/// Clears a six-word flash/effect block and its `+0x29` flag.
///
/// Words `0..5` and `9` are set to the `0x80C59298` constant (`0.0`); byte
/// `+0x29` is cleared. The block is used by the Morton flash and Wendy
/// transformation families.
///
/// # Original
/// `// synthetic base: 0x80C00000` (analysis address, not a runtime address).
/// `FUN_80c508a0`, address `0x80C508A0`, size 80 bytes,
/// `work/ghidra/rel-d_en_bossNP/export/80c508a0_FUN_80c508a0.c`.
///
/// # Arguments
/// * `block` - writable effect block.
///
/// # Side effects
/// Seven word stores and one byte store.
///
/// # Safety
/// `block + 0x2A` must be writable.
///
/// # Confidence
/// high - every store offset is literal.
pub unsafe fn clear_camera_move_state_80c508a0(block: usize) {
    let camera_move = DWmCameraMove::at(block);
    let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
    platform::write_u32(block, zero);
    camera_move.set_unk_4(f32::from_bits(zero));
    camera_move.set_unk_8(f32::from_bits(zero));
    camera_move.set_unk_c(f32::from_bits(zero));
    camera_move.set_unk_10(f32::from_bits(zero));
    camera_move.set_unk_14(f32::from_bits(zero));
    camera_move.set_unk_24(f32::from_bits(zero));
    camera_move.set_unk_29(0);
}
