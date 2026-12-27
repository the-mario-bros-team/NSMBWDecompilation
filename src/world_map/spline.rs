//! `dWmSpline_c`: 6 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::worldmap::*;
use crate::game::layouts::RecDWmSplineGetLengthToVector;
use crate::game::layouts::RecDWmSplineCalcCurrentPointBase;
use crate::game::layouts::RecDWmSplineCreateDummyPointBase;
use crate::game::layouts::RecWmTransformRecordCopyBase;
use crate::game::layouts::RecWmTransformRecordCopyDst;
use crate::game::layouts::WmFloatCell;
use crate::game::layouts::RecDWmSplineGetLengthToWeights;
use crate::game::layouts::RecDWmSplineCalcCurrentPointSegments;
use crate::game::layouts::RecDWmSplineCalcCurrentPointPoints;
use crate::game::layouts::{RecDWmSplineCalcCurrentPointTrack, RecDWmSplineCalcSplinePointCurrent, RecDWmSplineCalcSplinePointCursor, RecDWmSplineCalcSplinePointCurve, RecDWmSplineCalcSplinePointExtra, RecDWmSplineCalcSplinePointNext, RecDWmSplineCalcSplinePointPrev, RecDWmSplineCreateDummyPointCurrent, RecDWmSplineCreateDummyPointNextBase, RecDWmSplineCreateDummyPointPrev, RecDWmSplineCreateDummyPointPrev2, RecDWmSplineCreateDummyPointRecord, RecDWmSplineGetLengthToParam1, RecDWmSplineGetLengthToParam2, RecWmObjectReleaseObject};


/// Scans a vector table for a match and returns an accumulated weight.
///
/// The record layout is `+0x00` = pointer to weights, `+0x04` = pointer to
/// 3-float vectors, `+0x08` = count-minus-one. Vectors start at `+0x0C` with a
/// `0x0C` stride; weights start at `+0x0C` with a `0x14` stride. The loop runs
/// `count + 1` times. On each non-match it adds the corresponding weight
/// (rounded through `f32`) and advances. On a match it stops before adding that
/// weight.
///
/// The final comparison is literal: if the number of visited entries equals
/// `count + 1`, the function returns `-1.0` instead of the sum. This means a
/// match on the last scanned vector produces `-1.0`, while running out of
/// entries produces the full sum.
///
/// `// inferred:` a path/point weight lookup; no strings or callers confirm it.
///
/// # Original
/// - Ghidra: `FUN_80106C70` at `0x80106C70` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106c70_FUN_80106c70.c`
///
/// # Arguments
/// - `param_1`: record address; see layout above.
/// - `param_2`: address of the 3-float query vector.
///
/// # Returns
/// Accumulated weight, or `-1.0` in the last-slot-match case.
///
/// # Side effects
/// None; reads the record, vector table and weight table.
///
/// # Safety
/// All three pointers in the record must be valid for `count + 1` entries, and
/// `param_2` must point to three readable floats.
///
/// # Confidence
/// medium - the loop is explicit, but the `-1.0` result and record roles are
/// not explained by the evidence.
pub unsafe fn d_wm_spline_get_length_to(param_1: usize, param_2: usize) -> f64 {
    let count = RecDWmSplineGetLengthToParam1::at(param_1).unk_8() as i32;
    let weights = platform::read_u32(param_1) as usize;
    let vectors = RecDWmSplineGetLengthToParam1::at(param_1).unk_4() as usize;
    let mut visited: i32 = 1;
    let mut sum = read_f32(R2_5E78_ZERO) as f64;
    let mut vector_offset = 0x0Cusize;
    let mut weight_offset = 0x14usize;
    let mut remaining = count.wrapping_add(1);
    if count.wrapping_add(2) > 1 {
        loop {
            let vector = vectors + vector_offset;
            let matched = read_f32(vector) == read_f32(param_2)
                && RecDWmSplineGetLengthToVector::at(vector).unk_4() == RecDWmSplineGetLengthToParam2::at(param_2).unk_4()
                && RecDWmSplineGetLengthToVector::at(vector).unk_8() == RecDWmSplineGetLengthToParam2::at(param_2).unk_8();
            if matched {
                break;
            }
            vector_offset += 0x0C;
            visited += 1;
            // observed: the weight is read at `weights + offset - 8`; the
            // offset starts at 0x14, so the first weight is at +0x0C.
            let weight = WmFloatCell::at(weights + RecDWmSplineGetLengthToWeights::OFFSET_UNK_0 + weight_offset - 8).value();
            weight_offset += 0x14;
            // observed: the C rounds every addition through `float`.
            sum = (sum + weight as f64) as f32 as f64;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    if visited != count.wrapping_add(1) {
        sum
    } else {
        read_f32(R2_5E74_NEG1) as f64
    }
}

/// Copies a three-word transform record from a variable-length table.
///
/// The source is `*(base + 4) + (index + 1) * 0xC`. The original loads the
/// third word first, then the second, then the first, then stores them in
/// ascending order; this order is preserved for overlapping buffers.
///
/// # Original
/// - Ghidra: `FUN_80106B10` at `0x80106B10` (44 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106b10_FUN_80106b10.c`
///
/// # Arguments
/// * `dst` - three-word destination.
/// * `base` - structure whose word at `+4` points at the record table.
/// * `index` - signed record index; the table skips entry 0.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words at `dst`.
///
/// # Safety
/// `dst` must be writable for 12 bytes and the computed source readable.
///
/// # Confidence
/// high - every load and store is explicit.
pub unsafe fn wm_transform_record_copy(dst: usize, base: usize, index: i32) {
    let table = RecWmTransformRecordCopyBase::at(base).unk_4() as usize;
    let src = (table as isize + ((index as isize) + 1) * 0x0C) as usize;
    let word2 = platform::read_u32(src + 8);
    let word1 = platform::read_u32(src + 4);
    platform::write_u32(dst, platform::read_u32(src));
    RecWmTransformRecordCopyDst::at(dst).set_unk_4(word1);
    RecWmTransformRecordCopyDst::at(dst).set_unk_8(word2);
}

/// Releases one world-map object and optionally frees its storage.
///
/// Calls `0x802B9290(object+8)`, destroys the array at `object+0x10` through
/// `0x802DCB10(..., 0x8000FBF0)`, and only when `free_flag > 0` frees the object
/// with `0x802B9280(object)`.
///
/// # Original
/// - Ghidra: `FUN_80106190` at `0x80106190` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106190_FUN_80106190.c`
///
/// # Arguments
/// * `object` - object to release, or `0` for a no-op.
/// * `free_flag` - positive values free the object itself.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Releases two owned resources and may free the object.
///
/// # Safety
/// `object` must be null or live, and its `+8`/`+0x10` fields must be valid
/// handles for the two release helpers.
///
/// # Confidence
/// high - the null test, both release calls, and the signed free test are
/// explicit.
pub unsafe fn wm_object_release(object: usize, free_flag: i32) -> usize {
    if object != 0 {
        platform::call1(FUN_802B9290, RecWmObjectReleaseObject::at(object).unk_8());
        platform::call2(
            FUN_802DCB10,
            RecWmObjectReleaseObject::at(object).unk_10(),
            FUN_8000FBF0 as u32,
        );
        if free_flag > 0 {
            platform::call1(FUN_802B9280, object as u32);
        }
    }
    object
}

/// Samples a piecewise curve track at `value` and writes one float.
///
/// # Original
/// - Ghidra: `FUN_80106B40` at `0x80106B40` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106b40_FUN_80106b40.c`
///
/// # Arguments
/// * `value` - position along the track; consumed as each segment duration is
///   subtracted.
/// * `out` - one-float destination handed to `0x80106620`.
/// * `track` - record whose `+0x00` word is the segment array and whose `+0x08`
///   word is the segment count. Each segment is `0x14` bytes: `+0x00` point
///   count, `+0x08` point array, `+0x0C` duration.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80106620` once with the segment index and writes one float through
/// `out`.
///
/// # Safety
/// `track`, its segment array and every point array must be readable for the
/// counts stored in the record; `out` must be writable.
///
/// # Confidence
/// medium - the loop, loads and call are literal; the record layout is inferred
/// from the offsets, and the two `r2` constants are read at runtime rather than
/// inlined because their values are not in the export.
pub unsafe fn d_wm_spline_calc_current_point(mut value: f64, out: usize, track: usize) {
    let segments = platform::read_u32(track) as usize;
    let count = RecDWmSplineCalcCurrentPointTrack::at(track).unk_8();
    let mut segment = 0i32;
    let mut offset = 0usize;
    let mut remaining = count;
    if count > 0 {
        loop {
            let duration = WmFloatCell::at(segments + RecDWmSplineCalcCurrentPointSegments::OFFSET_UNK_C + offset).value() as f64;
            if !(value > duration) {
                let base = segments + (segment as usize) * 0x14;
                let points_count = (platform::read_u32(base) as i32).wrapping_sub(1);
                let points = RecDWmSplineCalcCurrentPointBase::at(base).unk_8() as usize;
                let mut offset = 0usize;
                let mut point = 0u32;
                let mut next = 0u32;
                let mut left = points_count;
                if points_count > 0 {
                    loop {
                        point = next;
                        let limit = WmFloatCell::at(points + RecDWmSplineCalcCurrentPointPoints::OFFSET_UNK_0 + offset).value() as f64;
                        if !(value > limit) {
                            break;
                        }
                        value = (value - limit) as f32 as f64;
                        offset += 4;
                        next = point + 1;
                        left -= 1;
                        point = 0;
                        if left == 0 {
                            break;
                        }
                    }
                }
                // The point index survives unless the inner loop exhausted its
                // counter, in which case Ghidra's `uVar5 = 0` store wins.
                let point_index = point;
                let point_scale =
                    WmFloatCell::at(points + RecDWmSplineCalcCurrentPointPoints::OFFSET_UNK_0 + point_index as usize * 4).value() as f64;
                let bias = read_f64(SDA2_5E70_DOUBLE);
                let numerator = (unsigned_to_double(point_index) - bias) as f32
                    + (value / point_scale) as f32;
                let denominator = (unsigned_to_double(points_count as u32) - bias) as f32;
                call_f64_u32_u32_u32(
                    FUN_80106620,
                    (numerator / denominator) as f64,
                    out as u32,
                    track as u32,
                    base as u32,
                );
                return;
            }
            value = (value - duration) as f32 as f64;
            offset += 0x14;
            segment += 1;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let last = segments + count.wrapping_sub(1).wrapping_mul(0x14) as u32 as usize;
    call_f64_u32_u32_u32(
        FUN_80106620,
        platform::read_f32(SDA2_5E54_FLOAT) as f64,
        out as u32,
        track as u32,
        last as u32,
    );
}

/// Interpolates one point of a four-control-point spline.
///
/// # Original
/// - Ghidra: `FUN_80106620` at `0x80106620` (648 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80106620_FUN_80106620.c`
///
/// # Arguments
/// * `t` - curve parameter in `0..=1` (incoming `f1`).
/// * `out` - three-float destination.
/// * `curve` - record with the control-point base at `+0x4` and the scale at
///   `+0x10`.
/// * `cursor` - record whose `+0x4` is the control-point index.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three floats to `out`.
///
/// # Safety
/// `out` must be writable for three floats and both records must be live.
///
/// # Confidence
/// medium - the four weights and the control-point arithmetic are literal; the
/// two `0x802E55A4` curve constants are addressed but not named by the export.
pub unsafe fn d_wm_spline_calc_spline_point(t: f64, out: usize, curve: usize, cursor: usize) {
    let index = RecDWmSplineCalcSplinePointCursor::at(cursor).unk_4();
    let base = RecDWmSplineCalcSplinePointCurve::at(curve).unk_4() as usize;
    let prev = (base as isize + (index - 1) as isize * 0xC) as usize;
    let next = (base as isize + (index + 1) as isize * 0xC) as usize;
    let current = (base as isize + index as isize * 0xC) as usize;
    let extra = (base as isize + (index + 2) as isize * 0xC) as usize;
    let p0x = read_f32(prev);
    let p0y = RecDWmSplineCalcSplinePointPrev::at(prev).unk_4();
    let p0z = RecDWmSplineCalcSplinePointPrev::at(prev).unk_8();
    let p1x = read_f32(next);
    let p1y = RecDWmSplineCalcSplinePointNext::at(next).unk_4();
    let p1z = RecDWmSplineCalcSplinePointNext::at(next).unk_8();
    let p2x = read_f32(current);
    let p2y = RecDWmSplineCalcSplinePointCurrent::at(current).unk_4();
    let p2z = RecDWmSplineCalcSplinePointCurrent::at(current).unk_8();
    let p3x = read_f32(extra);
    let p3y = RecDWmSplineCalcSplinePointExtra::at(extra).unk_4();
    let p3z = RecDWmSplineCalcSplinePointExtra::at(extra).unk_8();
    let curve_a = w103_call_f64_f64_f64(
        W103_FUN_802E55A4,
        t,
        read_f64(W103_R2_5E68),
    );
    let weight_a = curve_a as f32;
    let curve_b = w103_call_f64_f64_f64(
        W103_FUN_802E55A4,
        t,
        read_f64(W103_R2_5E60),
    );
    let weight_b = curve_b as f32;
    let scale = read_f32(W103_R2_5E58);
    let span = RecDWmSplineCalcSplinePointCurve::at(curve).unk_10();
    let t = t as f32;
    let q = read_f32(W103_R2_5E50);
    let w0 = span * ((scale * weight_a - weight_b) - t);
    let w1 = read_f32(W103_R2_5E54) + ((scale - span) * weight_b + (span - q) * weight_a);
    let w2 = span * (weight_b - weight_a);
    let w3 = span * t + ((span - scale) * weight_b + (q - scale * span) * weight_a);
    write_f32(out, p0x * w0 + p2x * w1 + p1x * w3 + p3x * w2);
    write_f32(out + 4, p0y * w0 + p2y * w1 + p1y * w3 + p3y * w2);
    write_f32(out + 8, p0z * w0 + p2z * w1 + p1z * w3 + p3z * w2);
}

/// Rebuilds one control point from its neighbours and appends the offset to
/// the next slot.
///
/// # Original
/// - Ghidra: `FUN_801068B0` at `0x801068B0` (608 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801068b0_FUN_801068b0.c`
///
/// # Arguments
/// * `record` - control-point record with the point base at `+0x4` and the
///   cursor at `+0x8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the three floats at the record base and writes the next point at
/// `(cursor + 1) * 0xC`.
///
/// # Safety
/// `record + 4` must point at at least `(cursor + 2) * 0xC` readable/writable
/// bytes.
///
/// # Confidence
/// medium - the three difference vectors, the cross product and the two calls
/// are literal; the two `0x80238270`/`0x801C1160` roles are inferred from their
/// matrix arguments.
pub unsafe fn d_wm_spline_create_dummy_point(record: usize) {
    let base = RecDWmSplineCreateDummyPointRecord::at(record).unk_4() as usize;
    // observed: the first three floats are rebuilt from the 3rd, 6th and 9th
    // neighbours before the cursor is read.
    write_f32(base, RecDWmSplineCreateDummyPointBase::at(base).unk_c() + RecDWmSplineCreateDummyPointBase::at(base).unk_18() - RecDWmSplineCreateDummyPointBase::at(base).unk_24());
    RecDWmSplineCreateDummyPointBase::at(base).set_unk_4(RecDWmSplineCreateDummyPointBase::at(base).unk_10() + RecDWmSplineCreateDummyPointBase::at(base).unk_1c() - RecDWmSplineCreateDummyPointBase::at(base).unk_28());
    RecDWmSplineCreateDummyPointBase::at(base).set_unk_8(RecDWmSplineCreateDummyPointBase::at(base).unk_14() + RecDWmSplineCreateDummyPointBase::at(base).unk_20() - RecDWmSplineCreateDummyPointBase::at(base).unk_2c());
    let cursor = RecDWmSplineCreateDummyPointRecord::at(record).unk_8();
    let current = (base as isize + cursor as isize * 0xC) as usize;
    let prev = (base as isize + (cursor - 1) as isize * 0xC) as usize;
    let prev2 = (base as isize + (cursor - 2) as isize * 0xC) as usize;
    let scale = read_f32(W103_R2_5E58);
    let angle = read_f32(W103_R2_5E4C);
    let mut offset = crate::platform::GuestLocal::new( [0f32; 3]);
    offset[0] = read_f32(current) * scale - read_f32(prev);
    offset[1] = RecDWmSplineCreateDummyPointCurrent::at(current).unk_4() * scale - RecDWmSplineCreateDummyPointPrev::at(prev).unk_4();
    offset[2] = RecDWmSplineCreateDummyPointCurrent::at(current).unk_8() * scale - RecDWmSplineCreateDummyPointPrev::at(prev).unk_8();
    let cx = read_f32(current) - read_f32(prev);
    let cy = RecDWmSplineCreateDummyPointCurrent::at(current).unk_4() - RecDWmSplineCreateDummyPointPrev::at(prev).unk_4();
    let cz = RecDWmSplineCreateDummyPointCurrent::at(current).unk_8() - RecDWmSplineCreateDummyPointPrev::at(prev).unk_8();
    let bx = read_f32(prev2) - read_f32(prev);
    let by = RecDWmSplineCreateDummyPointPrev2::at(prev2).unk_4() - RecDWmSplineCreateDummyPointPrev::at(prev).unk_4();
    let bz = RecDWmSplineCreateDummyPointPrev2::at(prev2).unk_8() - RecDWmSplineCreateDummyPointPrev::at(prev).unk_8();
    let mut cross = crate::platform::GuestLocal::new( [cy * bz - cz * by, cz * bx - cx * bz, cx * by - cy * bx]);
    let mut rotation = crate::platform::GuestLocal::new( [0u8; 0x30]);
    call_f64_u32_u32(
        W103_FUN_80238270,
        angle as f64,
        rotation.as_mut_ptr() as u32,
        cross.as_mut_ptr() as u32,
    );
    platform::call3(
        W103_FUN_801C1160,
        rotation.as_ptr() as u32,
        offset.as_ptr() as u32,
        offset.as_mut_ptr() as u32,
    );
    let next_base = (base as isize + (cursor + 1) as isize * 0xC) as usize;
    write_f32(next_base, offset[0] + read_f32(current));
    RecDWmSplineCreateDummyPointNextBase::at(next_base).set_unk_4(offset[1] + RecDWmSplineCreateDummyPointCurrent::at(current).unk_4());
    RecDWmSplineCreateDummyPointNextBase::at(next_base).set_unk_8(offset[2] + RecDWmSplineCreateDummyPointCurrent::at(current).unk_8());
}
