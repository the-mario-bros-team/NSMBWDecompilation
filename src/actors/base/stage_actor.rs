//! `dStageActor_c`: 1 function.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80064DA0 - hit-region probe
// ---------------------------------------------------------------------------

/// Tests a position plus a four-float region against the owner's hit shape.
///
/// The stage record is `0x80429E98 + (*(u8 *)(*(u32 *)0x8042A1C8 + 0x120E)) *
/// 0x3B0`; it is replaced by `0` when its `+0x2C` word is zero, and
/// `0x8008E410(record, owner)` then resolves the shape. `// inferred:` the shape
/// holds four `u16`s - `+0x00`/`+0x02` as the origin and `+0x04`/`+0x06` as the
/// extents.
///
/// With `P = *(f32 *)position`, `B = *(f32 *)region` (`B[0]` x, `B[1]` y,
/// `B[2]` width, `B[3]` height) and `H = *(f32 *)(object + 0x330/0x334)` as the
/// half-extents, the two probes are
///
/// * `x = P[0] + B[0] - B[2] - shape[0]`
/// * `y = B[3] + P[1] + B[1] + shape[1]`
///
/// and the routine returns `1` (the caller's "hit" value) as soon as one of the
/// four reject conditions fires:
///
/// * the record's `+0x0C` sub-object has bit `0` set at `+0x08`;
/// * `x + 2*B[2] < -H[0]` or `x > shape[2] + H[0]`;
/// * `y - 2*B[3] > H[1]` or `y < -(shape[3] + H[1])`.
///
/// # Original
/// - Ghidra: FUN_80064da0 at 0x80064DA0 (432 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80064da0_FUN_80064da0.c`
///
/// # Arguments
/// - `object`: gameplay actor (half-extents at `+0x330`/`+0x334`).
/// - `position`: three-float position, always `object + 0xAC` at the call sites.
/// - `region`: four floats `{x, y, width, height}`.
/// - `owner`: shape owner id, always `*(u8 *)(object + 0x349)`.
///
/// # Returns
/// `1` on any reject branch, `0` when the probe stays inside all four bands.
///
/// # Safety
/// `position` must be readable for 8 bytes and `region` for 16; the actor, its
/// stage record and the resolved shape pointers must be the live ones.
///
/// # Confidence
/// high for the arithmetic and the branch directions (every constant is an
/// `lfs` from `0x8042BB3C`/`0x8042BB40` and every `u16` goes through the
/// `0x43300000` double conversion); medium for the *meaning* of `1`, which the
/// caller [`fn_80064f50`] treats as a hit while the flags are literally
/// "outside the band".
///
/// Symbol: `dStageActor_c::outOfZone(Point3d, float*, unsigned char)`
pub unsafe fn fn_80064da0(object: usize, position: usize, region: usize, owner: u32) -> u32 {
    let local = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let index = platform::read_u8(local + 0x120E) as usize;
    let record = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize
        + index * W211_STAGE_RECORD_STRIDE_D;
    let record = if platform::read_u32(record + 0x2C) == 0 { 0 } else { record };
    // observed 0x80064E04: `li r5,0`, no out-region (a non-null r5 gets four floats).
    let shape = platform::call3(FN_HIT_SHAPE_8008E410_D, record as u32, owner, 0);
    if shape == 0 {
        return 1;
    }
    let shape = shape as usize;
    // Bit 0 skips only the left/right test below (`0x80064EB0 bc 4,2,0x80064EE8`).
    let skip_x_test =
        platform::read_u16(platform::read_u32(record + 0x0C) as usize + 0x08) & 1 != 0;
    let origin_x = platform::read_u16(shape) as f32;
    let origin_y = platform::read_u16(shape + 0x02) as f32;
    let extent_x = platform::read_u16(shape + 0x04) as f32;
    let extent_y = platform::read_u16(shape + 0x06) as f32;
    let x = platform::read_f32(position) + platform::read_f32(region)
        - platform::read_f32(region + 0x08)
        - origin_x;
    // `region[3] + (position.y + region[1])`, then the origin (`0x80064E44`,
    // `0x80064E6C`, `0x80064E90`): single precision, so the grouping matters.
    let y = platform::read_f32(region + 0x0C)
        + (platform::read_f32(position + 0x04) + platform::read_f32(region + 0x04))
        + origin_y;
    let half_x = platform::read_f32(object + 0x330);
    let half_y = platform::read_f32(object + 0x334);
    let scale = W211_TWO_8042BB40_D;
    if !skip_x_test
        && (x + scale * platform::read_f32(region + 0x08) < -half_x || extent_x + half_x < x)
    {
        return 1;
    }
    if half_y < y - scale * platform::read_f32(region + 0x0C) || y < -(extent_y + half_y) {
        return 1;
    }
    0
}
