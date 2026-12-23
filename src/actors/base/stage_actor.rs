//! `dStageActor_c`, an actor that belongs to an area of the stage.
//!
//! Its one function here, [`d_stage_actor_out_of_zone`], is the test that says a box has left
//! the actor's area; [`super::actor::d_actor_actor_scr_out_check`] uses it.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnkDStageActorOutOfZoneRecord};
use crate::game::layouts::{MVec3, PlUnk8008e410, SRangeDataF};
use crate::game::layouts::{DScStage};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x80064DA0 - hit-region probe
// ---------------------------------------------------------------------------

/// `outOfZone`: returns 1 when the box `region` at `position` is outside the
/// area numbered `owner` (the actor's area number).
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
/// caller [`d_actor_actor_scr_out_check`] treats as a hit while the flags are literally
/// "outside the band".
///
/// Symbol: `dStageActor_c::outOfZone(Point3d, float*, unsigned char)`
pub unsafe fn d_stage_actor_out_of_zone(object: usize, position: usize, region: usize, owner: u32) -> u32 {
    let local = platform::read_u32(PLAYER_ARRAY_8042A1C8) as usize;
    let index = DScStage::at(local).unk_120e() as usize;
    let record = platform::read_u32(W18_STAGE_TABLE_80429E98) as usize
        + index * W211_STAGE_RECORD_STRIDE_D;
    let record = if ActUnkDStageActorOutOfZoneRecord::at(record as usize).unk_2c() == 0 { 0 } else { record };
    // observed 0x80064E04: `li r5,0`, no out-region (a non-null r5 gets four floats).
    let shape = platform::call3(FN_HIT_SHAPE_8008E410_D, record as u32, owner, 0);
    if shape == 0 {
        return 1;
    }
    let shape = shape as usize;
    // Bit 0 skips only the left/right test below (`0x80064EB0 bc 4,2,0x80064EE8`).
    let skip_x_test =
        platform::read_u16(ActUnkDStageActorOutOfZoneRecord::at(record as usize).unk_c() as usize + 0x08) & 1 != 0;
    let origin_x = PlUnk8008e410::at(shape).unk_0() as f32;
    let origin_y = PlUnk8008e410::at(shape).unk_2() as f32;
    let extent_x = PlUnk8008e410::at(shape).unk_4() as f32;
    let extent_y = PlUnk8008e410::at(shape).unk_6() as f32;
    let x = MVec3::at(position).x() + SRangeDataF::at(region).unk_0()
        - SRangeDataF::at(region).unk_8()
        - origin_x;
    // `region[3] + (position.y + region[1])`, then the origin (`0x80064E44`,
    // `0x80064E6C`, `0x80064E90`): single precision, so the grouping matters.
    let y = SRangeDataF::at(region).unk_c()
        + (MVec3::at(position).y() + SRangeDataF::at(region).unk_4())
        + origin_y;
    let half_x = crate::game::layouts::DActor::at(object).unk_330().x();
    let half_y = crate::game::layouts::DActor::at(object).unk_330().y();
    let scale = W211_TWO_8042BB40_D;
    if !skip_x_test
        && (x + scale * SRangeDataF::at(region).unk_8() < -half_x || extent_x + half_x < x)
    {
        return 1;
    }
    if half_y < y - scale * SRangeDataF::at(region).unk_c() || y < -(extent_y + half_y) {
        return 1;
    }
    0
}
