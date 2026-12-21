//! `dWmCameraMove_c`: 3 functions.
//!
//! Moved from `src/game/bosses.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::bosses::*;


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
pub unsafe fn fn_80c509b0(object: usize) {
    let previous_x = platform::read_f32(object + 0x0C);
    let previous_y = platform::read_f32(object + 0x10);
    let previous_z = platform::read_f32(object + 0x14);

    call_fff_uu(
        0x8016_0AE0,
        platform::read_f32(object + 0x2C) as f64,
        platform::read_f32(object + 0x30) as f64,
        platform::read_f32(object + 0x34) as f64,
        (object + 0x0C) as u32,
        object as u32,
    );

    let delta_x = platform::read_f32(object + 0x0C) - previous_x;
    let delta_y = platform::read_f32(object + 0x10) - previous_y;
    let delta_z = platform::read_f32(object + 0x14) - previous_z;

    let travel = crate::platform::GuestLocal::new( [
        platform::read_f32(object + 0x0C) - platform::read_f32(object + 0x00),
        platform::read_f32(object + 0x10) - platform::read_f32(object + 0x04),
        platform::read_f32(object + 0x14) - platform::read_f32(object + 0x08),
    ]);

    platform::write_f32(object + 0x18, delta_x);
    platform::write_f32(object + 0x1C, delta_y);
    platform::write_f32(object + 0x20, delta_z);

    let length = call_f32_1(0x801C_14C0, travel.as_ptr() as u32) as f64;
    let limit = (platform::read_f32(object + 0x24) * platform::read_f32(object + 0x38)) as f64;
    // observed 0x80C50A68..0x80C50A80: `cror 2,1,2` sets CR0.EQ = (limit >=
    // length); `rlwinm ...3,31,31` extracts that EQ and the `rc` + `beq` skips
    // the store when it is zero, i.e. when limit < length (or unordered).
    if length <= limit {
        platform::write_u8(object + 0x28, 0);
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
pub unsafe fn fn_80c508f0(a: f64, b: f64, c: f64, d: f64, block: usize) {
    if platform::read_u8(block + 0x29) == 0 {
        let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
        for index in [0usize, 1, 2, 3, 4, 5, 9] {
            platform::write_u32(block + index * 4, zero);
        }
        platform::write_f32(block + 0x2C, a as f32);
        platform::write_f32(block + 0x30, b as f32);
        platform::write_f32(block + 0x34, c as f32);
        platform::write_f32(block + 0x38, d as f32);
        platform::write_u8(block + 0x29, 1);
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
pub unsafe fn fn_80c508a0(block: usize) {
    let zero = platform::read_u32(crate::platform::rel(0x80C5_9298));
    platform::write_u32(block, zero);
    platform::write_u32(block + 4, zero);
    platform::write_u32(block + 8, zero);
    platform::write_u32(block + 0x0C, zero);
    platform::write_u32(block + 0x10, zero);
    platform::write_u32(block + 0x14, zero);
    platform::write_u32(block + 0x24, zero);
    platform::write_u8(block + 0x29, 0);
}
