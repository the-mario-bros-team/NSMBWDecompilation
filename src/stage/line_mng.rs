//! `dLineMng_c`: 97 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DLineMng, MVec2};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800C1700
// ---------------------------------------------------------------------------

/// Tests line-type membership in the first table.
///
/// Scans the four words at `0x802F0FE8..0x802F0FF8` for `id` and returns `1`
/// on the first match, `0` after the last entry.
///
/// # Original
/// - Ghidra: `FUN_800c1700` at `0x800C1700` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1700_FUN_800c1700.c`
/// - observed: `piVar1 = &DAT_802f0fe8; do { if (param_1 == *piVar1)
///   return 1; piVar1 = piVar1 + 1; } while (piVar1 < &DAT_802f0ff8);`
///
/// # Arguments
/// - `id`: line-type id to look up.
///
/// # Returns
/// `1` when `id` is in the table, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the table is fixed data.
///
/// # Confidence
/// high - the scan bounds and match test are literal.
pub unsafe fn d_line_mng_is_unit_circle2x2(id: u32) -> u32 {
    let mut cursor = W38_TYPE_TABLE_A;
    loop {
        if id == read_u32(cursor) {
            return 1;
        }
        cursor += 4;
        if cursor >= W38_TYPE_TABLE_B {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C1740
// ---------------------------------------------------------------------------

/// Tests line-type membership in the second table.
///
/// Scans the words at `0x802F0FF8..0x802F1018` exactly like [`d_line_mng_is_unit_circle2x2`].
///
/// # Original
/// - Ghidra: `FUN_800c1740` at `0x800C1740` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1740_FUN_800c1740.c`
/// - observed: `piVar1 = &DAT_802f0ff8; do { if (param_1 == *piVar1)
///   return 1; piVar1 = piVar1 + 1; } while (piVar1 < s_Layout__802f1018);`
///
/// # Arguments
/// - `id`: line-type id to look up.
///
/// # Returns
/// `1` when `id` is in the table, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the table is fixed data.
///
/// # Confidence
/// high - the scan bounds and match test are literal.
pub unsafe fn d_line_mng_is_unit_circle4x4(id: u32) -> u32 {
    let mut cursor = W38_TYPE_TABLE_B;
    loop {
        if id == read_u32(cursor) {
            return 1;
        }
        cursor += 4;
        if cursor >= W38_TYPE_TABLE_B_END {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C1780
// ---------------------------------------------------------------------------

/// Flips a line object's facing flag and speed sign.
///
/// Toggles the byte at `+0x68` and negates the float at `+0x60`.
///
/// # Original
/// - Ghidra: `FUN_800c1780` at `0x800C1780` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1780_FUN_800c1780.c`
/// - observed: `*(byte *)(param_1 + 0x68) = *(byte *)(param_1 + 0x68) ^ 1;`,
///   `*(float *)(param_1 + 0x60) = -*(float *)(param_1 + 0x60);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `obj+0x60` and `obj+0x68`.
///
/// # Safety
/// `obj..obj+0x69` must be writable.
///
/// # Confidence
/// high - two stores, both literal.
pub unsafe fn d_line_mng_change_dir(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_mng.set_unk_68(line_mng.unk_68() ^ 1);
    line_mng.set_unk_60(-line_mng.unk_60());
}

// ---------------------------------------------------------------------------
// 0x800C17A0
// ---------------------------------------------------------------------------

/// Looks up the line type for a point.
///
/// When the zone test at `0x80070BA0` returns zero, forwards the two
/// coordinates to the zone lookup at `0x80070BF0`; otherwise returns zero.
///
/// # Original
/// - Ghidra: `FUN_800c17a0` at `0x800C17A0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c17a0_FUN_800c17a0.c`
/// - observed: `iVar1 = FUN_80070ba0(0); if (iVar1 == 0) {
///   uVar2 = FUN_80070bf0(param_1,param_2,0); } return uVar2;`
///
/// # Arguments
/// - `x`, `y`: query point (original parameters are doubles).
///
/// # Returns
/// The zone lookup result, or `0` when the zone test is non-zero.
///
/// # Side effects
/// Calls the two zone functions (see Safety).
///
/// # Safety
/// The zone functions at `0x80070BA0`/`0x80070BF0` must be live.
///
/// # Confidence
/// medium - the branch and forwarding are literal; the zone roles are
/// inferred from the argument shapes.
pub unsafe fn d_line_mng_get_line_unit_no(x: f64, y: f64) -> u32 {
    // observed 0x800C17A8..0x800C17C8: f1/f2 are still the point when
    // `getUnitType(x, y, 0)` is called.
    if crate::platform::guest_fn!(W38_ZONE_TEST, fn(u32, f64, f64) -> u32)(0, x, y) == 0 {
        // observed 0x800C17E4 `rlwinm r31,r3,0,24,31` / 0x800C17EC `mr r3,r31` -
        // the lookup result is zero-extended to its low byte before the return.
        return w33_call2_f64_u32_arg(W38_ZONE_LOOKUP, x, y, 0) & 0xFF;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800C19E0
// ---------------------------------------------------------------------------

/// Computes the slope and intercept of the line through two points.
///
/// When the x difference is non-zero, stores `(b.y - a.y) / (b.x - a.x)` at
/// `slope` and `b.y - slope * b.x` at `intercept`, returning true.
///
/// # Original
/// - Ghidra: `FUN_800c19e0` at `0x800C19E0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c19e0_FUN_800c19e0.c`
/// - observed: `fVar3 = fVar1 - *param_1; bVar4 = fVar3 !=
///   *(float *)(unaff_r2 + -0x6844); if (bVar4) { fVar3 =
///   (fVar2 - param_1[1]) / fVar3; *param_3 = fVar3; *param_4 =
///   fVar2 - fVar3 * fVar1; } return bVar4;`
///
/// # Arguments
/// - `a`, `b`: addresses of two `[x, y]` float pairs.
/// - `slope`, `intercept`: writable single-float outputs.
///
/// # Returns
/// True when the line is non-vertical.
///
/// # Side effects
/// Writes `slope` and `intercept` on success.
///
/// # Safety
/// `a`, `b`, `slope` and `intercept` must be readable/writable for their
/// sizes.
///
/// # Confidence
/// high - the guard, division and two stores are literal.
pub unsafe fn d_line_mng_line_cross_slope_check(a: usize, b: usize, slope: usize, intercept: usize) -> bool {
    let bx = MVec2::at(b).x();
    let by = MVec2::at(b).y();
    let dx = bx - MVec2::at(a).x();
    let non_vertical = dx != read_f32(W38_F_6844);
    if non_vertical {
        let value = (by - MVec2::at(a).y()) / dx;
        write_f32(slope, value);
        write_f32(intercept, by - value * bx);
    }
    non_vertical
}

// ---------------------------------------------------------------------------
// 0x800C1A40
// ---------------------------------------------------------------------------

/// Tests whether `v` lies within the tolerance-expanded span of `a`/`b`.
///
/// The pair is ordered first, then `v` is compared against
/// `(min - eps? )` uses the `-0x6810` margin: the test is
/// `lo - margin <= v <= hi + margin` in single precision.
///
/// # Original
/// - Ghidra: `FUN_800c1a40` at `0x800C1A40` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1a40_FUN_800c1a40.c`
/// - observed: `dVar1 = param_2; if (param_2 < param_1) { dVar1 =
///   param_1; param_1 = param_2; } if (((double)(float)(param_1 -
///   (double)*(float *)(unaff_r2 + -0x6810)) <= param_3) && (param_3 <=
///   (double)(float)(dVar1 + (double)*(float *)(unaff_r2 + -0x6810))))
///   return 1; return 0;`
///
/// # Arguments
/// - `a`, `b`: span endpoints.
/// - `v`: value to test.
///
/// # Returns
/// `1` when `v` is in range, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the ordering and the two single-precision bounds are literal.
pub unsafe fn d_line_mng_line_cross_range_check(a: f64, b: f64, v: f64) -> u32 {
    let mut lo = a;
    let mut hi = b;
    if b < a {
        hi = a;
        lo = b;
    }
    let margin = read_f32(W38_F_6810) as f64;
    let lower = (lo - margin) as f32 as f64;
    let upper = (hi + margin) as f32 as f64;
    if lower <= v && v <= upper {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800C1E10
// ---------------------------------------------------------------------------

/// Tests two relative vectors against a squared radius.
///
/// Forms `d0 = |b|^2 - radius` and `d1 = |a|^2 - radius` in double precision,
/// then applies the zero-float comparison: returns `1` on exact zero, `0`
/// when the pair straddles the radius interval, `1` otherwise.
///
/// # Original
/// - Ghidra: `FUN_800c1e10` at `0x800C1E10` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1e10_FUN_800c1e10.c`
/// - observed: `fVar1 = (float)((double)(*param_3 * *param_3 +
///   param_3[1] * param_3[1]) - param_1); if (fVar1 ==
///   *(float *)(unaff_r2 + -0x6844)) return 1;` then the straddle test on
///   `fVar1`/`fVar2` against the same zero float.
///
/// # Arguments
/// - `radius`: squared radius (double in the original).
/// - `a`, `b`: addresses of two `[x, y]` float pairs.
///
/// # Returns
/// `1` or `0` as described above.
///
/// # Side effects
/// None.
///
/// # Safety
/// `a` and `b` must each be readable for eight bytes.
///
/// # Confidence
/// high - the squared distances and the comparison chain are literal.
pub unsafe fn d_line_mng_line_cross_chk3(radius: f64, a: usize, b: usize) -> u32 {
    let zero = read_f32(W38_F_6844);
    // observed: `fmuls`, `fmuls`, `fadds`, `fsubs`: each rounds to single.
    let (bx, by) = (MVec2::at(b).x() as f64, MVec2::at(b).y() as f64);
    let d_b = crate::platform::fsubs(
        crate::platform::fadds(
            crate::platform::fmuls(bx, bx) as f64,
            crate::platform::fmuls(by, by) as f64,
        ) as f64,
        radius,
    );
    if d_b == zero {
        return 1;
    }
    let (ax, ay) = (MVec2::at(a).x() as f64, MVec2::at(a).y() as f64);
    let d_a = crate::platform::fsubs(
        crate::platform::fadds(
            crate::platform::fmuls(ax, ax) as f64,
            crate::platform::fmuls(ay, ay) as f64,
        ) as f64,
        radius,
    );
    u32::from((d_b < zero && d_a >= zero) || (d_b >= zero && d_a < zero))
}

// ---------------------------------------------------------------------------
// 0x800C2700
// ---------------------------------------------------------------------------

/// Runs the first circle test and records its bearing.
///
/// Offsets the centre by the `-0x6800` half-extent, rewrites `a`/`b` as
/// relative vectors, runs [`d_line_mng_line_cross_chk3`] with the `-0x67F0` radius and,
/// on success, stores the `0x801611C0` bearing at `+100` plus the centre at
/// `+0x50`/`+0x54`, then transitions to state `0x80359210`.
///
/// # Original
/// - Ghidra: `FUN_800c2700` at `0x800C2700` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2700_FUN_800c2700.c`
/// - observed: `fVar2 = param_2[1] - *(float *)(unaff_r2 + -0x6800);`,
///   `fVar3 = *param_2 + *(float *)(unaff_r2 + -0x6800);`,
///   `fVar1 = *(float *)(unaff_r2 + -0x67f0);` followed by the four relative
///   stores, `iVar4 = FUN_800c1e10((double)fVar1, param_3, param_4);`,
///   `uVar5 = FUN_801611c0((double)param_4[1], (double)*param_4);` and the
///   stores/transition to `&DAT_80359210`.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place as
///   relative vectors.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result.
///
/// # Side effects
/// Rewrites `a`/`b` and, on success, writes `obj+0x50..+0x54` and `obj+100`
/// and calls the transition slot.
///
/// # Safety
/// `center`, `a` and `b` must be readable/writable for eight bytes; `obj`
/// must support the `+0x6C` transition.
///
/// # Confidence
/// medium - the arithmetic and stores are literal; the bearing and state
/// roles are inferred from the call shape.
pub unsafe fn d_line_mng_line_f_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(center);
    let m_vec2_view = MVec2::at(b);
    let m_vec2_view_a = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let off = read_f32(W38_F_6800);
    let rel_y = m_vec2.y() - off;
    let rel_x = m_vec2.x() + off;
    m_vec2_view.set_y(m_vec2_view.y() - rel_y);
    m_vec2_view.set_x(m_vec2_view.x() - rel_x);
    m_vec2_view_a.set_x(m_vec2_view_a.x() - rel_x);
    m_vec2_view_a.set_y(m_vec2_view_a.y() - rel_y);
    let result = d_line_mng_line_cross_chk3(read_f32(W38_F_67F0) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2_view.y() as f64, m_vec2_view.x() as f64) as u16;
        let cx = m_vec2.x();
        let cy = m_vec2.y();
        line_mng.set_unk_64(angle);
        line_mng.set_unk_50(cx);
        line_mng.set_unk_54(cy);
        w38_transition(obj, 0x8035_9210);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C27F0
// ---------------------------------------------------------------------------

/// Runs the offset circle test with a clamped angle.
///
/// Same shape as [`d_line_mng_line_f_cross_chk`] but uses the `-0x6818`/`-0x67EC` pair, adds
/// `0xC100` to the bearing, clamps it to `[0x100, 0x40FF]` (returning `0`
/// when `>= 0x4200`), stores it plus `0x3F00`, flips via [`d_line_mng_change_dir`]
/// and transitions to state `0x80359250`.
///
/// # Original
/// - Ghidra: `FUN_800c27f0` at `0x800C27F0` (312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c27f0_FUN_800c27f0.c`
/// - observed: the `-0x6818` centre offset, the `-0x67ec` radius,
///   `uVar6 = sVar5 + 0xc100; if (uVar6 < 0x4200) { if (uVar6 < 0x100)
///   uVar6 = 0x100; else if (0x40ff < uVar6) uVar6 = 0x40ff; ...` and the
///   `+ 0x3f00` store with the `&DAT_80359250` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Rewrites `a`/`b` and, on success, writes `obj+0x50..+0x54`, `obj+100`,
/// flips `obj` and transitions to `0x80359250`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - the arithmetic, clamp and stores are literal; the angle bias
/// roles are inferred.
pub unsafe fn d_line_mng_circle_ul2_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(center);
    let m_vec2_view = MVec2::at(b);
    let m_vec2_view_a = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let off = read_f32(W38_F_6818);
    let rel_y = m_vec2.y() - off;
    let rel_x = m_vec2.x() + off;
    m_vec2_view.set_y(m_vec2_view.y() - rel_y);
    m_vec2_view.set_x(m_vec2_view.x() - rel_x);
    m_vec2_view_a.set_x(m_vec2_view_a.x() - rel_x);
    m_vec2_view_a.set_y(m_vec2_view_a.y() - rel_y);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67EC) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2_view.y() as f64, m_vec2_view.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0xc100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let cx = m_vec2.x();
            let cy = m_vec2.y();
            line_mng.set_unk_64(value.wrapping_add(0x3f00));
            line_mng.set_unk_50(cx);
            line_mng.set_unk_54(cy);
            crate::platform::guest_fn!(0x800C_1780usize, fn(usize))(obj);
            w38_transition(obj, 0x8035_9250);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2930
// ---------------------------------------------------------------------------

/// Runs the y-offset circle test with a clamped angle.
///
/// Offsets only the y centre by `-0x6818`, uses the `-0x67EC` radius, adds
/// `0x100` to the bearing, stores the clamped value minus `0x100`, flips
/// and transitions to state `0x80359290`.
///
/// # Original
/// - Ghidra: `FUN_800c2930` at `0x800C2930` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2930_FUN_800c2930.c`
/// - observed: `fVar3 = param_2[1] - *(float *)(unaff_r2 + -0x6818);`,
///   `*param_4 = *param_4 - fVar1;`, the `-0x67ec` radius,
///   `uVar6 = sVar5 + 0x100;`, `*(ushort *)(param_1 + 100) = uVar6 - 0x100;`
///   and the `&DAT_80359290` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_ul2_cross_chk`], with state `0x80359290`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_circle_ur2_cross_chk(
    obj: usize,
    center: usize,
    a: usize,
    b: usize,
) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(center);
    let m_vec2_view = MVec2::at(b);
    let m_vec2_view_a = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cx = m_vec2.x();
    let rel_y = m_vec2.y() - read_f32(W38_F_6818);
    m_vec2_view.set_x(m_vec2_view.x() - cx);
    m_vec2_view.set_y(m_vec2_view.y() - rel_y);
    m_vec2_view_a.set_x(m_vec2_view_a.x() - cx);
    m_vec2_view_a.set_y(m_vec2_view_a.y() - rel_y);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67EC) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(
            W38_ANGLE_CONV,
            m_vec2_view.y() as f64,
            m_vec2_view.x() as f64,
        ) as i16;
        let mut value = (angle as u16).wrapping_add(0x100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let origin = MVec2::at(center);
            let x = origin.x();
            let y = origin.y();
            line_mng.set_unk_64(value.wrapping_sub(0x100));
            line_mng.set_unk_50(x);
            line_mng.set_unk_54(y);
            crate::platform::guest_fn!(0x800C_1780usize, fn(usize))(obj);
            w38_transition(obj, 0x8035_9290);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2A60
// ---------------------------------------------------------------------------

/// Runs the x-offset circle test with a clamped angle.
///
/// Offsets only the x centre by `+0x6818`, uses the `-0x67EC` radius, adds
/// `0x8100` to the bearing, stores the clamped value plus `0x7F00` and
/// transitions to state `0x803592D0` without a flip.
///
/// # Original
/// - Ghidra: `FUN_800c2a60` at `0x800C2A60` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2a60_FUN_800c2a60.c`
/// - observed: `fVar3 = *param_2 + *(float *)(unaff_r2 + -0x6818);`,
///   `uVar6 = sVar5 + 0x8100;`, `*(ushort *)(param_1 + 100) =
///   uVar6 + 0x7f00;` and the `&DAT_803592d0` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_ul2_cross_chk`] without the flip, with state `0x803592D0`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_circle_dl2_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2_view_center = MVec2::at(center);
    let m_vec2 = MVec2::at(b);
    let m_vec2_view = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cy = MVec2::at(center).y();
    let rel_x = m_vec2_view_center.x() + read_f32(W38_F_6818);
    m_vec2.set_x(m_vec2.x() - rel_x);
    m_vec2.set_y(m_vec2.y() - cy);
    m_vec2_view.set_x(m_vec2_view.x() - rel_x);
    m_vec2_view.set_y(m_vec2_view.y() - cy);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67EC) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2.y() as f64, m_vec2.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0x8100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            line_mng.set_unk_64(value.wrapping_add(0x7f00));
            line_mng.set_unk_50(m_vec2_view_center.x());
            line_mng.set_unk_54(cy);
            w38_transition(obj, 0x8035_92D0);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2B90
// ---------------------------------------------------------------------------

/// Runs the unoffset circle test with a clamped angle.
///
/// Uses the centre unmodified with the `-0x67EC` radius, adds `0x4100` to
/// the bearing, stores the clamped value plus `0xBF00` and transitions to
/// state `0x80359310` without a flip.
///
/// # Original
/// - Ghidra: `FUN_800c2b90` at `0x800C2B90` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2b90_FUN_800c2b90.c`
/// - observed: `*param_4 = *param_4 - fVar1;` with no offset,
///   `uVar6 = sVar5 + 0x4100;`, `*(ushort *)(param_1 + 100) =
///   uVar6 + 0xbf00;` and the `&DAT_80359310` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_ul2_cross_chk`] without the flip, with state `0x80359310`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_circle_dr2_cross_chk(
    obj: usize,
    center: usize,
    a: usize,
    b: usize,
) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(b);
    let m_vec2_view = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cx = MVec2::at(center).x();
    let cy = MVec2::at(center).y();
    m_vec2.set_x(m_vec2.x() - cx);
    m_vec2.set_y(m_vec2.y() - cy);
    m_vec2_view.set_x(m_vec2_view.x() - cx);
    m_vec2_view.set_y(m_vec2_view.y() - cy);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67EC) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2.y() as f64, m_vec2.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0x4100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let origin = MVec2::at(center);
            let x = origin.x();
            let y = origin.y();
            line_mng.set_unk_64(value.wrapping_add(0xbf00));
            line_mng.set_unk_50(x);
            line_mng.set_unk_54(y);
            w38_transition(obj, 0x8035_9310);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2CB0
// ---------------------------------------------------------------------------

/// Runs the second-family y-offset circle test with a clamped angle.
///
/// Offsets only the y centre by `-0x67E8`, uses the `-0x67E4` radius, adds
/// `0x100` to the bearing, stores the clamped value minus `0x100`, flips
/// and transitions to state `0x80359350`.
///
/// # Original
/// - Ghidra: `FUN_800c2cb0` at `0x800C2CB0` (304 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2cb0_FUN_800c2cb0.c`
/// - observed: `fVar3 = param_2[1] - *(float *)(unaff_r2 + -0x67e8);`,
///   `fVar2 = *(float *)(unaff_r2 + -0x67e4);`,
///   `uVar6 = sVar5 + 0x100;`, `*(ushort *)(param_1 + 100) = uVar6 - 0x100;`
///   and the `&DAT_80359350` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_ur2_cross_chk`], with state `0x80359350`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_line_rhur_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(center);
    let m_vec2_view = MVec2::at(b);
    let m_vec2_view_a = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cx = m_vec2.x();
    let rel_y = m_vec2.y() - read_f32(W38_F_67E8);
    m_vec2_view.set_x(m_vec2_view.x() - cx);
    m_vec2_view.set_y(m_vec2_view.y() - rel_y);
    m_vec2_view_a.set_x(m_vec2_view_a.x() - cx);
    m_vec2_view_a.set_y(m_vec2_view_a.y() - rel_y);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67E4) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(
            W38_ANGLE_CONV,
            m_vec2_view.y() as f64,
            m_vec2_view.x() as f64,
        ) as i16;
        let mut value = (angle as u16).wrapping_add(0x100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let origin = MVec2::at(center);
            let x = origin.x();
            let y = origin.y();
            line_mng.set_unk_64(value.wrapping_sub(0x100));
            line_mng.set_unk_50(x);
            line_mng.set_unk_54(y);
            crate::platform::guest_fn!(0x800C_1780usize, fn(usize))(obj);
            w38_transition(obj, 0x8035_9350);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2DE0
// ---------------------------------------------------------------------------

/// Runs the second-family both-offset circle test with a clamped angle.
///
/// Offsets the centre on both axes by `-0x67E8`, uses the `-0x67E4` radius,
/// adds `0xC100` to the bearing, stores the clamped value plus `0x3F00`,
/// flips and transitions to state `0x80359390`.
///
/// # Original
/// - Ghidra: `FUN_800c2de0` at `0x800C2DE0` (312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2de0_FUN_800c2de0.c`
/// - observed: `fVar2 = param_2[1] - *(float *)(unaff_r2 + -0x67e8);`,
///   `fVar3 = *param_2 + *(float *)(unaff_r2 + -0x67e8);`,
///   `uVar6 = sVar5 + 0xc100;`, `*(ushort *)(param_1 + 100) =
///   uVar6 + 0x3f00;` and the `&DAT_80359390` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_ul2_cross_chk`], with state `0x80359390`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_line_rhul_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(center);
    let m_vec2_view = MVec2::at(b);
    let m_vec2_view_a = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let off = read_f32(W38_F_67E8);
    let rel_y = m_vec2.y() - off;
    let rel_x = m_vec2.x() + off;
    m_vec2_view.set_y(m_vec2_view.y() - rel_y);
    m_vec2_view.set_x(m_vec2_view.x() - rel_x);
    m_vec2_view_a.set_x(m_vec2_view_a.x() - rel_x);
    m_vec2_view_a.set_y(m_vec2_view_a.y() - rel_y);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67E4) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2_view.y() as f64, m_vec2_view.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0xc100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            line_mng.set_unk_64(value.wrapping_add(0x3f00));
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            crate::platform::guest_fn!(0x800C_1780usize, fn(usize))(obj);
            w38_transition(obj, 0x8035_9390);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C2F20
// ---------------------------------------------------------------------------

/// Runs the second-family x-offset circle test with a clamped angle.
///
/// Offsets only the x centre by `+0x67E8`, uses the `-0x67E4` radius, adds
/// `0x8100` to the bearing, stores the clamped value plus `0x7F00` and
/// transitions to state `0x803593D0` without a flip.
///
/// # Original
/// - Ghidra: `FUN_800c2f20` at `0x800C2F20` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2f20_FUN_800c2f20.c`
/// - observed: `fVar3 = *param_2 + *(float *)(unaff_r2 + -0x67e8);`,
///   `uVar6 = sVar5 + 0x8100;`, `*(ushort *)(param_1 + 100) =
///   uVar6 + 0x7f00;` and the `&DAT_803593d0` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_dl2_cross_chk`], with state `0x803593D0`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_line_rhll_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2_view_center = MVec2::at(center);
    let m_vec2 = MVec2::at(b);
    let m_vec2_view = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cy = MVec2::at(center).y();
    let rel_x = m_vec2_view_center.x() + read_f32(W38_F_67E8);
    m_vec2.set_x(m_vec2.x() - rel_x);
    m_vec2.set_y(m_vec2.y() - cy);
    m_vec2_view.set_x(m_vec2_view.x() - rel_x);
    m_vec2_view.set_y(m_vec2_view.y() - cy);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67E4) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2.y() as f64, m_vec2.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0x8100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let origin = MVec2::at(center);
            let x = origin.x();
            let y = origin.y();
            line_mng.set_unk_64(value.wrapping_add(0x7f00));
            line_mng.set_unk_50(x);
            line_mng.set_unk_54(y);
            w38_transition(obj, 0x8035_93D0);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C3050
// ---------------------------------------------------------------------------

/// Runs the second-family unoffset circle test with a clamped angle.
///
/// Uses the centre unmodified with the `-0x67E4` radius, adds `0x4100` to
/// the bearing, stores the clamped value plus `0xBF00` and transitions to
/// state `0x80359410` without a flip.
///
/// # Original
/// - Ghidra: `FUN_800c3050` at `0x800C3050` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c3050_FUN_800c3050.c`
/// - observed: `*param_4 = *param_4 - fVar1;` with no offset,
///   `uVar6 = sVar5 + 0x4100;`, `*(ushort *)(param_1 + 100) =
///   uVar6 + 0xbf00;` and the `&DAT_80359410` transition.
///
/// # Arguments
/// - `obj`: line object.
/// - `center`: address of the `[x, y]` circle centre.
/// - `a`, `b`: addresses of two `[x, y]` float pairs rewritten in place.
///
/// # Returns
/// The [`d_line_mng_line_cross_chk3`] result, or `0` when the clamped range fails.
///
/// # Side effects
/// Same shape as [`d_line_mng_circle_dr2_cross_chk`], with state `0x80359410`.
///
/// # Safety
/// Same as [`d_line_mng_line_f_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_circle_ul2_cross_chk`].
pub unsafe fn d_line_mng_line_rhlr_cross_chk(obj: usize, center: usize, a: usize, b: usize) -> u32 {
    let d_line_mng_line_cross_chk3 =
        crate::platform::guest_fn!(0x800C_1E10usize, fn(f64, usize, usize) -> u32);
    let m_vec2 = MVec2::at(b);
    let m_vec2_view = MVec2::at(a);
    let line_mng = DLineMng::at(obj);
    let cx = MVec2::at(center).x();
    let cy = MVec2::at(center).y();
    m_vec2.set_x(m_vec2.x() - cx);
    m_vec2.set_y(m_vec2.y() - cy);
    m_vec2_view.set_x(m_vec2_view.x() - cx);
    m_vec2_view.set_y(m_vec2_view.y() - cy);
    let mut result = d_line_mng_line_cross_chk3(read_f32(W38_F_67E4) as f64, a, b);
    if result != 0 {
        let angle = call2_f64_i32(W38_ANGLE_CONV, m_vec2.y() as f64, m_vec2.x() as f64) as i16;
        let mut value = (angle as u16).wrapping_add(0x4100);
        if value < 0x4200 {
            if value < 0x100 {
                value = 0x100;
            } else if 0x40ff < value {
                value = 0x40ff;
            }
            let origin = MVec2::at(center);
            let x = origin.x();
            let y = origin.y();
            line_mng.set_unk_64(value.wrapping_add(0xbf00));
            line_mng.set_unk_50(x);
            line_mng.set_unk_54(y);
            w38_transition(obj, 0x8035_9410);
        } else {
            result = 0;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800C3BC0
// ---------------------------------------------------------------------------

/// Applies the subtract-variant angle blend at `+100`.
///
/// When `flag` is zero, writes `base - hash_3079926_b_82942_b90(stored)`; otherwise
/// writes `base + line_angle_normalise_plus_c000(stored)`.
///
/// # Original
/// - Ghidra: `FUN_800c3bc0` at `0x800C3BC0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c3bc0_FUN_800c3bc0.c`
/// - observed: `if (param_3 == 0) { sVar1 = FUN_800c3b50(*(undefined2 *)
///   (param_1 + 100)); *(short *)(param_1 + 100) = param_2 - sVar1; }
///   else { sVar1 = thunk_FUN_800c3bac(...); *(short *)(param_1 + 100) =
///   param_2 + sVar1; }`
///
/// # Arguments
/// - `obj`: line object.
/// - `base`: angle base value.
/// - `flag`: selects the subtract (`0`) or add (non-zero) variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `obj+100`.
///
/// # Safety
/// `obj+100..obj+102` must be writable.
///
/// # Confidence
/// high - the branch and arithmetic are literal; the thunk target is
/// [`line_angle_normalise_plus_c000`].
pub unsafe fn d_line_mng_calc_rotate_to_circle_rev(obj: usize, base: i16, flag: u32) {
    let line_mng = DLineMng::at(obj);
    let stored = line_mng.unk_64();
    if flag == 0 {
        let delta = crate::platform::call1(0x800C_3B50, stored as u32) as u16;
        line_mng.set_unk_64(((base as i32) - delta as i32) as u16);
    } else {
        let delta = crate::platform::call1(0x800C_3BA0, stored as u32) as u16;
        line_mng.set_unk_64(((base as i32) + delta as i32) as u16);
    }
}

// ---------------------------------------------------------------------------
// 0x800C3C30
// ---------------------------------------------------------------------------

/// Applies the add-variant angle blend at `+100`.
///
/// The mirror image of [`d_line_mng_calc_rotate_to_circle_rev`]: when `flag` is zero, writes
/// `base + hash_3079926_b_82942_b90(stored)`; otherwise writes `base - line_angle_normalise_plus_c000`.
///
/// # Original
/// - Ghidra: `FUN_800c3c30` at `0x800C3C30` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c3c30_FUN_800c3c30.c`
/// - observed: `if (param_3 == 0) { sVar1 = FUN_800c3b50(...); *(short *)
///   (param_1 + 100) = param_2 + sVar1; } else { sVar1 =
///   thunk_FUN_800c3bac(...); *(short *)(param_1 + 100) = param_2 - sVar1;
///   }`
///
/// # Arguments
/// - `obj`: line object.
/// - `base`: angle base value.
/// - `flag`: selects the add (`0`) or subtract (non-zero) variant.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `obj+100`.
///
/// # Safety
/// `obj+100..obj+102` must be writable.
///
/// # Confidence
/// high - the branch and arithmetic are literal.
pub unsafe fn d_line_mng_calc_rotate_to_circle_prev(obj: usize, base: i16, flag: u32) {
    let line_mng = DLineMng::at(obj);
    let stored = line_mng.unk_64();
    if flag == 0 {
        let delta = crate::platform::call1(0x800C_3B50, stored as u32) as u16;
        line_mng.set_unk_64(((base as i32) + delta as i32) as u16);
    } else {
        let delta = crate::platform::call1(0x800C_3BA0, stored as u32) as u16;
        line_mng.set_unk_64(((base as i32) - delta as i32) as u16);
    }
}

// ---------------------------------------------------------------------------
// 0x800C3CA0
// ---------------------------------------------------------------------------

/// Dispatches the first line-type state machine on the adjusted point.
///
/// Looks up the point kind with [`d_line_mng_get_line_unit_no`], then handles kinds
/// `1, 4, 5, 9, 0xD, 0x12, 0x13, 0x19, 0x1F`: stores the point at
/// `+0x50`, blends the `+100` angle via [`d_line_mng_calc_rotate_to_circle_rev`]/
/// [`d_line_mng_calc_rotate_to_circle_prev`] when the kind is one of the angle kinds, flips via
/// [`d_line_mng_change_dir`] on the recorded flag sense and transitions to the
/// matching `0x80358xxx` record. Returns `1` on a handled kind, `0`
/// otherwise.
///
/// # Original
/// - Ghidra: `FUN_800c3ca0` at `0x800C3CA0` (956 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c3ca0_FUN_800c3ca0.c`
/// - observed: `uVar7 = FUN_802dcd74();` keeps `param_1`/`param_2` as the
///   object/previous-id pair; `uVar4 = FUN_800c17a0((double)*param_3,
///   (double)param_3[1]);` then the switch on `uVar4` with the
///   `+0x50`/`+0x54` stores, the `FUN_800c1700`/`FUN_800c1740` gates,
///   the `+0x6c` transitions and `FUN_802dcdc0(uVar4);`.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `obj`: line object.
/// - `prev_id`: previous line-type id (the dispatcher's type word).
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: flip/blend selector.
///
/// # Returns
/// `1` when a case handled the kind, `0` otherwise. (Ghidra prints `void`
/// but the `0x800C4B50` dispatcher tests the result, which the epilogue
/// preserves.)
///
/// # Side effects
/// Writes `obj+0x50..+0x54` and `obj+100` on handled kinds, may flip
/// `obj` and calls the transition slot.
///
/// # Safety
/// `obj` must support the `+0x6C` transition; `point` must be readable
/// for eight bytes.
///
/// # Confidence
/// medium - the switch, stores and transitions are literal; the object and
/// state meanings are inferred from the dispatcher call sites.
pub unsafe fn d_line_mng_mov_to_rightupper(obj: usize, prev_id: u32, point: usize, flag: u32) -> u32 {
    let m_vec2 = MVec2::at(point);
    let line_mng = DLineMng::at(obj);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let result = match kind {
        1 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 1 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8E90);
            }
            1
        }
        4 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_8FD0);
            1
        }
        5 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 5 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8F10);
            }
            1
        }
        9 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9010);
            1
        }
        0xD => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9150);
            1
        }
        0x12 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x7fff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0x7fff, flag));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9250);
            1
        }
        0x13 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xc000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0xc000u16 as i16, flag));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9310);
            1
        }
        0x19 => {
            let y = m_vec2.y() + read_f32(W38_F_6818);
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(y);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x7fff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0x7fff, flag));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9390);
            1
        }
        0x1F => {
            let y = m_vec2.y() + read_f32(W38_F_6818);
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(y);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xc000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0xc000u16 as i16, flag));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9410);
            1
        }
        _ => 0,
    };
    result
}

// ---------------------------------------------------------------------------
// 0x800C4060
// ---------------------------------------------------------------------------

/// Dispatches the second line-type state machine on the adjusted point.
///
/// Handles kinds `2, 0xB, 0xF, 0x11, 0x14, 0x17, 0x1B` with the same store,
/// angle-blend, flip and transition shape as [`d_line_mng_mov_to_rightupper`] but the
/// `0x3FFF`/`0x8000` angle pair and the `0x80358ED0..0x803593D0` records.
///
/// # Original
/// - Ghidra: `FUN_800c4060` at `0x800C4060` (828 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4060_FUN_800c4060.c`
/// - observed: the `FUN_802dcd74` prologue, the
///   `FUN_800c17a0` kind lookup, the if-chain on `iVar3` with the
///   `+0x50` stores, the `FUN_800c1700`/`FUN_800c1740` gates,
///   the `FUN_800c3bc0`/`FUN_800c3c30` blends and the `+0x6c` transitions.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `obj`: line object.
/// - `prev_id`: previous line-type id.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: flip/blend selector.
///
/// # Returns
/// `1` when a kind matched, `0` otherwise.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_to_rightupper`].
///
/// # Safety
/// Same as [`d_line_mng_mov_to_rightupper`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_mov_to_rightupper`].
pub unsafe fn d_line_mng_mov_to_rightlower(obj: usize, prev_id: u32, point: usize, flag: u32) -> u32 {
    let m_vec2 = MVec2::at(point);
    let line_mng = DLineMng::at(obj);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let result = match kind {
        2 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 2 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8ED0);
            }
            1
        }
        0xB => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9090);
            1
        }
        0xF => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_91D0);
            1
        }
        0x11 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x3fff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0x3fff, flag));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9290);
            1
        }
        0x14 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x8000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0x8000u16 as i16, flag));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_92D0);
            1
        }
        0x17 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x3fff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0x3fff, flag));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9350);
            1
        }
        0x1B => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x8000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0x8000u16 as i16, flag));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_93D0);
            1
        }
        _ => 0,
    };
    result
}

// ---------------------------------------------------------------------------
// 0x800C43A0
// ---------------------------------------------------------------------------

/// Dispatches the third line-type state machine on the adjusted point.
///
/// Handles kinds `2, 5, 6, 0xA, 0xE, 0x11, 0x14, 0x1A, 0x1E`. The angle
/// blends receive `countLeadingZeros(flag) >> 5` rather than the raw flag,
/// and the `0x1A`/`0x1E` cases offset the stored point by `-0x6818` on x
/// and `+0x6818` on y.
///
/// # Original
/// - Ghidra: `FUN_800c43a0` at `0x800C43A0` (988 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c43a0_FUN_800c43a0.c`
/// - observed: the `FUN_802dcd74` prologue, the switch on the
///   `FUN_800c17a0` kind, `uVar3 = countLeadingZeros(param_4);`
///   `FUN_800c3c30(iVar4,0,uVar3 >> 5);` in the angle cases and the
///   `*param_3 - fVar1` / `fVar2 + fVar1` offset stores.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `obj`: line object.
/// - `prev_id`: previous line-type id.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: flip selector; the angle blends use its zero test.
///
/// # Returns
/// `1` when a kind matched, `0` otherwise.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_to_rightupper`], with the offset stores in `0x1A`/`0x1E`.
///
/// # Safety
/// Same as [`d_line_mng_mov_to_rightupper`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_mov_to_rightupper`].
pub unsafe fn d_line_mng_mov_to_leftupper(obj: usize, prev_id: u32, point: usize, flag: u32) -> u32 {
    let m_vec2 = MVec2::at(point);
    let line_mng = DLineMng::at(obj);
    let blend = flag.leading_zeros() >> 5;
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let result = match kind {
        2 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 2 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8ED0);
            }
            1
        }
        5 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 5 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8F10);
            }
            1
        }
        6 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 6 {
                if flag == 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8F50);
            }
            1
        }
        0xA => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_90D0);
            1
        }
        0xE => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9190);
            1
        }
        0x11 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0, blend));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9290);
            1
        }
        0x14 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xbfff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0xbfffu16 as i16, blend));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_92D0);
            1
        }
        0x1A => {
            let off = read_f32(W38_F_6818);
            line_mng.set_unk_50(m_vec2.x() - off);
            line_mng.set_unk_54(m_vec2.y() + off);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0, blend));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9350);
            1
        }
        0x1E => {
            let off = read_f32(W38_F_6818);
            line_mng.set_unk_50(m_vec2.x() - off);
            line_mng.set_unk_54(m_vec2.y() + off);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xbfff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, 0xbfffu16 as i16, blend));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_93D0);
            1
        }
        _ => 0,
    };
    result
}

// ---------------------------------------------------------------------------
// 0x800C4780
// ---------------------------------------------------------------------------

/// Dispatches the fourth line-type state machine on the adjusted point.
///
/// Handles kinds `1, 4, 6, 8, 0xC, 0x12, 0x13, 0x16, 0x1C` with the same
/// converted-flag angle blends. The `0x16`/`0x1C` cases offset only the x
/// coordinate by `-0x6818`.
///
/// # Original
/// - Ghidra: `FUN_800c4780` at `0x800C4780` (972 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4780_FUN_800c4780.c`
/// - observed: the `FUN_802dcd74` prologue, the switch on the
///   `FUN_800c17a0` kind, `uVar3 = countLeadingZeros(param_4);`
///   `FUN_800c3c30(iVar4,0x4000,uVar3 >> 5);` and the
///   `*(float *)(iVar4 + 0x50) = fVar1 - fVar2;` offset stores.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `obj`: line object.
/// - `prev_id`: previous line-type id.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: flip selector; the angle blends use its zero test.
///
/// # Returns
/// `1` when a kind matched, `0` otherwise.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_to_leftupper`], with the x-only offset in `0x16`/`0x1C`.
///
/// # Safety
/// Same as [`d_line_mng_mov_to_rightupper`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_mov_to_rightupper`].
pub unsafe fn d_line_mng_mov_to_leftlower(obj: usize, prev_id: u32, point: usize, flag: u32) -> u32 {
    let m_vec2 = MVec2::at(point);
    let line_mng = DLineMng::at(obj);
    let blend = flag.leading_zeros() >> 5;
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let result = match kind {
        1 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 1 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8E90);
            }
            1
        }
        4 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_8F90);
            1
        }
        6 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if prev_id != 6 {
                if flag != 0 {
                    d_line_mng_change_dir(obj);
                }
                w38_transition(obj, 0x8035_8F50);
            }
            1
        }
        8 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9050);
            1
        }
        0xC => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9110);
            1
        }
        0x12 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x4000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0x4000, blend));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9250);
            1
        }
        0x13 => {
            line_mng.set_unk_50(m_vec2.x());
            line_mng.set_unk_54(m_vec2.y());
            if d_line_mng_is_unit_circle2x2(prev_id) == 0 && d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xffff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, -1, blend));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9310);
            1
        }
        0x16 => {
            let x = m_vec2.x() - read_f32(W38_F_6818);
            line_mng.set_unk_54(m_vec2.y());
            line_mng.set_unk_50(x);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0x4000);
            } else {
                crate::platform::in_frame(0x800C_3C30, || d_line_mng_calc_rotate_to_circle_prev(obj, 0x4000, blend));
            }
            if flag == 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9390);
            1
        }
        0x1C => {
            let x = m_vec2.x() - read_f32(W38_F_6818);
            line_mng.set_unk_54(m_vec2.y());
            line_mng.set_unk_50(x);
            if d_line_mng_is_unit_circle4x4(prev_id) == 0 {
                line_mng.set_unk_64(0xffff);
            } else {
                crate::platform::in_frame(0x800C_3BC0, || d_line_mng_calc_rotate_to_circle_rev(obj, -1, blend));
            }
            if flag != 0 {
                d_line_mng_change_dir(obj);
            }
            w38_transition(obj, 0x8035_9410);
            1
        }
        _ => 0,
    };
    result
}

// ---------------------------------------------------------------------------
// 0x800C4B50
// ---------------------------------------------------------------------------

/// Tries the first three state machines with expanding point offsets.
///
/// Looks up the kind with [`d_line_mng_get_line_unit_no`], tries [`d_line_mng_mov_to_rightlower`] at
/// `(x + off, y)`, then [`d_line_mng_mov_to_rightupper`] at `(x + off, y + off)`, then
/// [`d_line_mng_mov_to_leftupper`] at `(x, y + off)` with the zero-tested flag, and finally
/// transitions to `0x80358E50` when all three decline.
///
/// # Original
/// - Ghidra: `FUN_800c4b50` at `0x800C4B50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4b50_FUN_800c4b50.c`
/// - observed: `uVar2 = FUN_800c17a0((double)*param_2,(double)param_2[1]);`
///   `local_14 = param_2[1]; local_18 = *param_2 + *(float *)(unaff_r2 +
///   -0x6818); iVar3 = FUN_800c4060(param_1,uVar2,&local_18,param_3); if
///   (iVar3 == 0) { local_14 = param_2[1] + *(float *)(unaff_r2 +
///   -0x6818); iVar3 = FUN_800c3ca0(...); if (iVar3 == 0) { local_18 =
///   *param_2; uVar1 = countLeadingZeros(param_3); iVar3 =
///   FUN_800c43a0(param_1,uVar2,&local_18,uVar1 >> 5); ...`
///
/// # Arguments
/// - `obj`: line object.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: forward selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls the three state machines and, when all decline, transitions to
/// `0x80358E50`.
///
/// # Safety
/// `point` must be readable for eight bytes; `obj` must support the
/// `+0x6C` transition.
///
/// # Confidence
/// high - the lookup, the three offset updates and the retry chain are
/// literal.
pub unsafe fn d_line_mng_mov_frm_rightupper(obj: usize, point: usize, flag: u32) {
    let m_vec2 = MVec2::at(point);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let off = read_f32(W38_F_6818);
    let mut local = crate::platform::GuestLocal::new( [m_vec2.x() + off, m_vec2.y()]);
    let mut result = crate::platform::in_frame(0x800C_4060, || d_line_mng_mov_to_rightlower(obj, kind, local.as_ptr() as usize, flag));
    if result == 0 {
        local[1] = m_vec2.y() + off;
        result = crate::platform::in_frame(0x800C_3CA0, || d_line_mng_mov_to_rightupper(obj, kind, local.as_ptr() as usize, flag));
        if result == 0 {
            local[0] = m_vec2.x();
            let blend = flag.leading_zeros() >> 5;
            result = crate::platform::in_frame(0x800C_43A0, || d_line_mng_mov_to_leftupper(obj, kind, local.as_ptr() as usize, blend));
            if result == 0 {
                w38_transition(obj, 0x8035_8E50);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C4C50
// ---------------------------------------------------------------------------

/// Tries the second three state machines with shrinking point offsets.
///
/// Looks up the kind, tries [`d_line_mng_mov_to_leftupper`] at `(x - off, y)`, then
/// [`d_line_mng_mov_to_leftlower`] at `(x - off, y - off)`, then [`d_line_mng_mov_to_rightlower`] at
/// `(x, y - off)` with the zero-tested flag, and finally transitions to
/// `0x80358E50` when all decline.
///
/// # Original
/// - Ghidra: `FUN_800c4c50` at `0x800C4C50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4c50_FUN_800c4c50.c`
/// - observed: `local_18 = *param_2 - *(float *)(unaff_r2 + -0x6818); ...`
///   `FUN_800c43a0`, then `local_14 = param_2[1] - *(float *)(
///   unaff_r2 + -0x6818); ... FUN_800c4780`, then `local_18 = *param_2;`
///   `uVar1 = countLeadingZeros(param_3); FUN_800c4060(...,uVar1 >> 5);
///
/// # Arguments
/// - `obj`: line object.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: forward selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_frm_rightupper`].
///
/// # Safety
/// Same as [`d_line_mng_mov_frm_rightupper`].
///
/// # Confidence
/// high - the retry chain is literal.
pub unsafe fn d_line_mng_mov_frm_leftlower(obj: usize, point: usize, flag: u32) {
    let m_vec2 = MVec2::at(point);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let off = read_f32(W38_F_6818);
    let mut local = crate::platform::GuestLocal::new( [m_vec2.x() - off, m_vec2.y()]);
    let mut result = crate::platform::in_frame(0x800C_43A0, || d_line_mng_mov_to_leftupper(obj, kind, local.as_ptr() as usize, flag));
    if result == 0 {
        local[1] = m_vec2.y() - off;
        result = crate::platform::in_frame(0x800C_4780, || d_line_mng_mov_to_leftlower(obj, kind, local.as_ptr() as usize, flag));
        if result == 0 {
            local[0] = m_vec2.x();
            let blend = flag.leading_zeros() >> 5;
            result = crate::platform::in_frame(0x800C_4060, || d_line_mng_mov_to_rightlower(obj, kind, local.as_ptr() as usize, blend));
            if result == 0 {
                w38_transition(obj, 0x8035_8E50);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C4D50
// ---------------------------------------------------------------------------

/// Tries the third three state machines with expanding/shrinking offsets.
///
/// Looks up the kind, tries [`d_line_mng_mov_to_rightupper`] at `(x + off, y)`, then
/// [`d_line_mng_mov_to_rightlower`] at `(x + off, y - off)`, then [`d_line_mng_mov_to_leftlower`] at
/// `(x, y - off)` with the zero-tested flag, and finally transitions to
/// `0x80358E50` when all decline.
///
/// # Original
/// - Ghidra: `FUN_800c4d50` at `0x800C4D50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4d50_FUN_800c4d50.c`
/// - observed: `local_18 = *param_2 + *(float *)(unaff_r2 + -0x6818); ...`
///   `FUN_800c3ca0`, then `local_14 = param_2[1] - *(float *)(
///   unaff_r2 + -0x6818); ... FUN_800c4060`, then `local_18 = *param_2;`
///   `uVar1 = countLeadingZeros(param_3); FUN_800c4780(...,uVar1 >> 5);
///
/// # Arguments
/// - `obj`: line object.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: forward selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_frm_rightupper`].
///
/// # Safety
/// Same as [`d_line_mng_mov_frm_rightupper`].
///
/// # Confidence
/// high - the retry chain is literal.
pub unsafe fn d_line_mng_mov_frm_rightlower(obj: usize, point: usize, flag: u32) {
    let m_vec2 = MVec2::at(point);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let off = read_f32(W38_F_6818);
    let mut local = crate::platform::GuestLocal::new( [m_vec2.x() + off, m_vec2.y()]);
    let mut result = crate::platform::in_frame(0x800C_3CA0, || d_line_mng_mov_to_rightupper(obj, kind, local.as_ptr() as usize, flag));
    if result == 0 {
        local[1] = m_vec2.y() - off;
        result = crate::platform::in_frame(0x800C_4060, || d_line_mng_mov_to_rightlower(obj, kind, local.as_ptr() as usize, flag));
        if result == 0 {
            local[0] = m_vec2.x();
            let blend = flag.leading_zeros() >> 5;
            result = crate::platform::in_frame(0x800C_4780, || d_line_mng_mov_to_leftlower(obj, kind, local.as_ptr() as usize, blend));
            if result == 0 {
                w38_transition(obj, 0x8035_8E50);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C4E50
// ---------------------------------------------------------------------------

/// Tries the fourth three state machines with shrinking/expanding offsets.
///
/// Looks up the kind, tries [`d_line_mng_mov_to_leftlower`] at `(x - off, y)`, then
/// [`d_line_mng_mov_to_leftupper`] at `(x - off, y + off)`, then [`d_line_mng_mov_to_rightupper`] at
/// `(x, y + off)` with the zero-tested flag, and finally transitions to
/// `0x80358E50` when all decline.
///
/// # Original
/// - Ghidra: `FUN_800c4e50` at `0x800C4E50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4e50_FUN_800c4e50.c`
/// - observed: `local_18 = *param_2 - *(float *)(unaff_r2 + -0x6818); ...`
///   `FUN_800c4780`, then `local_14 = param_2[1] + *(float *)(
///   unaff_r2 + -0x6818); ... FUN_800c43a0`, then `local_18 = *param_2;`
///   `uVar1 = countLeadingZeros(param_3); FUN_800c3ca0(...,uVar1 >> 5);
///
/// # Arguments
/// - `obj`: line object.
/// - `point`: address of the `[x, y]` float pair.
/// - `flag`: forward selector.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_line_mng_mov_frm_rightupper`].
///
/// # Safety
/// Same as [`d_line_mng_mov_frm_rightupper`].
///
/// # Confidence
/// high - the retry chain is literal.
pub unsafe fn d_line_mng_mov_frm_leftupper(obj: usize, point: usize, flag: u32) {
    let m_vec2 = MVec2::at(point);
    let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(m_vec2.x() as f64, m_vec2.y() as f64));
    let off = read_f32(W38_F_6818);
    let mut local = crate::platform::GuestLocal::new( [m_vec2.x() - off, m_vec2.y()]);
    let mut result = crate::platform::in_frame(0x800C_4780, || d_line_mng_mov_to_leftlower(obj, kind, local.as_ptr() as usize, flag));
    if result == 0 {
        local[1] = m_vec2.y() + off;
        result = crate::platform::in_frame(0x800C_43A0, || d_line_mng_mov_to_leftupper(obj, kind, local.as_ptr() as usize, flag));
        if result == 0 {
            local[0] = m_vec2.x();
            let blend = flag.leading_zeros() >> 5;
            result = crate::platform::in_frame(0x800C_3CA0, || d_line_mng_mov_to_rightupper(obj, kind, local.as_ptr() as usize, blend));
            if result == 0 {
                w38_transition(obj, 0x8035_8E50);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C55E0
// ---------------------------------------------------------------------------

/// Enters the first slope handler at the lower x edge.
///
/// Clamps `+0x40` with [`line_clamp_x_to_target_span`], writes the `-0x2000` angle `0xE000`
/// and recomputes `+0x44` from the anchor pair.
///
/// # Original
/// - Ghidra: `FUN_800c55e0` at `0x800C55E0` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c55e0_FUN_800c55e0.c`
/// - observed: `FUN_800c3ad0(); *(undefined2 *)(param_1 + 100) = 0xe000;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Side effects
/// Writes `+0x38`-relative `+0x40` via the clamp, the angle at `+100` and the
/// y point at `+0x44`.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - the call, the constant and the two-term formula are literal.
pub unsafe fn d_line_mng_initialize_state_left45(obj: usize) {
    let line_mng = DLineMng::at(obj);
    crate::platform::guest_fn!(0x800C_3AD0usize, fn(usize))(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xe000);
    let y = (line_mng.unk_54() - half) + (line_mng.unk_40() - line_mng.unk_50());
    line_mng.set_unk_44(y);
}

// ---------------------------------------------------------------------------
// 0x800C5650
// ---------------------------------------------------------------------------

/// Advances the first slope handler by one frame.
///
/// Moves `+0x40` by `+0x60 * (-0x67C8)`, derives `+0x44` from the anchor,
/// and asks the contact query whether to revert or to retry the neighbouring
/// dispatchers.
///
/// # Original
/// - Ghidra: `FUN_800c5650` at `0x800C5650` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5650_FUN_800c5650.c`
/// - observed: `fVar4 = *(float *)(param_1 + 0x60) * *(float *)(unaff_r2 +
///   -0x67c8); ... iVar6 = FUN_800c18b0(); if (iVar6 == 0) { ... }`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40` and `+0x44`; may call
/// [`d_line_mng_mov_frm_rightupper`] / [`d_line_mng_mov_frm_leftlower`] or restore the saved x/y words.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable and `obj+0x50` must be an
/// `[x, y]` pair for the dispatchers.
///
/// # Confidence
/// high - the two branches and every store are literal.
pub unsafe fn d_line_mng_execute_state_left45(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateLeft45Obj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67C8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateLeft45Obj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(step);
    line_mng.set_unk_40(x);
    let y = (line_mng.unk_54() - half) + (x - line_mng.unk_50());
    line_mng.set_unk_44(y);
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67C8);
        crate::game::layouts::RecDLineMngExecuteStateLeft45Obj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateLeft45Obj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(step2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C5740
// ---------------------------------------------------------------------------

/// Enters the mirrored slope handler at the upper x edge.
///
/// The mirror of [`d_line_mng_initialize_state_left45`]: angle `0xA000` and a subtractive `+0x44`.
///
/// # Original
/// - Ghidra: `FUN_800c5740` at `0x800C5740` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5740_FUN_800c5740.c`
/// - observed: `FUN_800c3ad0(); *(undefined2 *)(param_1 + 100) = 0xa000;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x40` via the clamp, `+100` and `+0x44`.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_right45(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xa000);
    line_mng.set_unk_44(line_mng.unk_54() - (line_mng.unk_40() - line_mng.unk_50()));
}

// ---------------------------------------------------------------------------
// 0x800C57A0
// ---------------------------------------------------------------------------

/// Advances the mirrored slope handler by one frame.
///
/// Same step as [`d_line_mng_execute_state_left45`] but with a negated `+0x3C` and the mirrored
/// y formula; reverts the saved x/y words when the contact query fires.
///
/// # Original
/// - Ghidra: `FUN_800c57a0` at `0x800C57A0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c57a0_FUN_800c57a0.c`
/// - observed: `*(float *)(param_1 + 0x3c) = -fVar3; ... *(float *)
///   (param_1 + 0x44) = *(float *)(param_1 + 0x54) - (fVar4 - *(float *)
///   (param_1 + 0x50));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40`, `+0x44`; may call [`d_line_mng_mov_frm_rightlower`] /
/// [`d_line_mng_mov_frm_leftupper`].
///
/// # Safety
/// Same as [`d_line_mng_execute_state_left45`].
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_execute_state_right45(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateRight45Obj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67C8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateRight45Obj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(-step);
    line_mng.set_unk_40(x);
    line_mng.set_unk_44(line_mng.unk_54() - (x - line_mng.unk_50()));
    let half = read_f32(W38_F_6818);
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                crate::platform::in_frame(0x800C_4D50, || d_line_mng_mov_frm_rightlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            crate::platform::in_frame(0x800C_4E50, || d_line_mng_mov_frm_leftupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67C8);
        crate::game::layouts::RecDLineMngExecuteStateRight45Obj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateRight45Obj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(-step2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C5890
// ---------------------------------------------------------------------------

/// Enters the vertical-edge handler at the upper x edge.
///
/// Clamps `+0x40`, writes the `0xC000` angle and one subtractive y term.
///
/// # Original
/// - Ghidra: `FUN_800c5890` at `0x800C5890` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5890_FUN_800c5890.c`
/// - observed: `*(undefined2 *)(param_1 + 100) = 0xc000; *(float *)
///   (param_1 + 0x44) = *(float *)(param_1 + 0x54) - fVar1;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_side(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xc000);
    line_mng.set_unk_44(line_mng.unk_54() - half);
}

// ---------------------------------------------------------------------------
// 0x800C58F0
// ---------------------------------------------------------------------------

/// Advances the positive-x horizontal handler by one frame.
///
/// Sets the delta pair to `(+0x60, 0)`, moves `+0x40` by `+0x60` and tests the
/// anchor at `+0x50`; the contact path restores the two saved words.
///
/// # Original
/// - Ghidra: `FUN_800c58f0` at `0x800C58F0` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c58f0_FUN_800c58f0.c`
/// - observed: `*(float *)(param_1 + 0x38) = *(float *)(param_1 + 0x60);
///   *(undefined4 *)(param_1 + 0x3c) = uVar1; ...`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40`; may call [`d_line_mng_mov_frm_rightlower`] /
/// [`d_line_mng_mov_frm_leftlower`].
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_execute_state_side(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let zero = read_u32(W38_F_6844);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).unk_44();
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).unk_40();
    let speed = line_mng.unk_60();
    line_mng.set_unk_38(speed);
    crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).set_unk_3c( zero);
    line_mng.set_unk_40(line_mng.unk_40() + speed);
    let half = read_f32(W38_F_6818);
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                crate::platform::in_frame(0x800C_4D50, || d_line_mng_mov_frm_rightlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).set_unk_44( saved_y);
        crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).set_unk_38( crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).unk_60());
        crate::game::layouts::RecDLineMngExecuteStateSideObj::at(obj as usize).set_unk_3c( read_u32(W38_F_6844));
    }
}

// ---------------------------------------------------------------------------
// 0x800C59C0
// ---------------------------------------------------------------------------

/// Enters the positive-y horizontal handler at the low y edge.
///
/// Clamps `+0x44` with [`line_clamp_y_to_target_span`], clears the angle and places `+0x40`
/// at the anchor plus the `-0x6818` half-extent.
///
/// # Original
/// - Ghidra: `FUN_800c59c0` at `0x800C59C0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c59c0_FUN_800c59c0.c`
/// - observed: `FUN_800c3b10(); *(undefined2 *)(param_1 + 100) = 0;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_height(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0);
    line_mng.set_unk_40(line_mng.unk_50() + half);
}

// ---------------------------------------------------------------------------
// 0x800C5A20
// ---------------------------------------------------------------------------

/// Advances the positive-y horizontal handler by one frame.
///
/// Sets `+0x38` to zero, `+0x3C` to `+0x60`, moves `+0x44` by `+0x60` and uses
/// the `+0x54` limit; the contact path restores both saved words.
///
/// # Original
/// - Ghidra: `FUN_800c5a20` at `0x800C5A20` (204 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5a20_FUN_800c5a20.c`
/// - observed: `*(undefined4 *)(param_1 + 0x38) = *(undefined4 *)(unaff_r2 +
///   -0x6844); ... FUN_800c4d50(param_1,param_1 + 0x50,1);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x44`; may call [`d_line_mng_mov_frm_rightupper`] /
/// [`d_line_mng_mov_frm_rightlower`] with the forward flag `1`.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_execute_state_height(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let zero = read_u32(W38_F_6844);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).unk_44();
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).unk_40();
    let speed = line_mng.unk_60();
    crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).set_unk_38( zero);
    line_mng.set_unk_3c(speed);
    line_mng.set_unk_44(line_mng.unk_44() + speed);
    let half = read_f32(W38_F_6818);
    if w41_line_contact(obj) == 0 {
        let limit = line_mng.unk_54();
        if !(line_mng.unk_44() < limit - half) {
            if limit <= line_mng.unk_44() {
                crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            crate::platform::in_frame(0x800C_4D50, || d_line_mng_mov_frm_rightlower(obj, obj + DLineMng::OFFSET_UNK_50, 1));
        }
    } else {
        crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).set_unk_44( saved_y);
        crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).set_unk_38( read_u32(W38_F_6844));
        crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).set_unk_3c( crate::game::layouts::RecDLineMngExecuteStateHeightObj::at(obj as usize).unk_60());
    }
}

// ---------------------------------------------------------------------------
// 0x800C5AF0
// ---------------------------------------------------------------------------

/// Enters the negative-y horizontal handler at the low y edge.
///
/// Byte-for-byte the same entry as [`d_line_mng_initialize_state_height`]; the difference between the
/// two handlers is in their update halves.
///
/// # Original
/// - Ghidra: `FUN_800c5af0` at `0x800C5AF0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5af0_FUN_800c5af0.c`
/// - observed: `FUN_800c3b10(); *(undefined2 *)(param_1 + 100) = 0;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal, identical to [`d_line_mng_initialize_state_height`].
pub unsafe fn d_line_mng_initialize_state_corner_height_line(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0);
    line_mng.set_unk_40(line_mng.unk_50() + half);
}

// ---------------------------------------------------------------------------
// 0x800C5B50
// ---------------------------------------------------------------------------

/// Advances the negative-y horizontal handler by one frame.
///
/// Identical to [`d_line_mng_execute_state_height`] except that the low-limit branch transitions
/// to the state record `0x80358FD0` instead of retrying [`d_line_mng_mov_frm_rightlower`].
///
/// # Original
/// - Ghidra: `FUN_800c5b50` at `0x800C5B50` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5b50_FUN_800c5b50.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x6c) + 0x18))
///   (param_1 + 0x6c,&DAT_80358fd0);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x44`; may call [`d_line_mng_mov_frm_rightupper`] or transition
/// through `+0x6C`.
///
/// # Safety
/// `obj+0x38..obj+0x70` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_execute_state_corner_height_line(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let zero = read_u32(W38_F_6844);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).unk_44();
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).unk_40();
    let speed = line_mng.unk_60();
    crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).set_unk_38( zero);
    line_mng.set_unk_3c(speed);
    line_mng.set_unk_44(line_mng.unk_44() + speed);
    let half = read_f32(W38_F_6818);
    if w41_line_contact(obj) == 0 {
        let limit = line_mng.unk_54();
        if !(line_mng.unk_44() < limit - half) {
            if limit <= line_mng.unk_44() {
                crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            w38_transition(obj, 0x8035_8FD0);
        }
    } else {
        crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).set_unk_44( saved_y);
        crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).set_unk_38( read_u32(W38_F_6844));
        crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).set_unk_3c( crate::game::layouts::RecDLineMngExecuteStateCornerHeightLineObj::at(obj as usize).unk_60());
    }
}

// ---------------------------------------------------------------------------
// 0x800C5C30
// ---------------------------------------------------------------------------

/// Enters the second vertical-edge handler at the upper x edge.
///
/// Same shape as [`d_line_mng_initialize_state_side`] but writes the angle first and then the
/// `+0x44` term; both stores are unconditional in the export.
///
/// # Original
/// - Ghidra: `FUN_800c5c30` at `0x800C5C30` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5c30_FUN_800c5c30.c`
/// - observed: `*(undefined2 *)(param_1 + 100) = 0xc000; *(float *)
///   (param_1 + 0x44) = *(float *)(param_1 + 0x54) - fVar1;`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_corner_side_line(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xc000);
    line_mng.set_unk_44(line_mng.unk_54() - half);
}

// ---------------------------------------------------------------------------
// 0x800C5C90
// ---------------------------------------------------------------------------

/// Advances the negative-x horizontal handler by one frame.
///
/// Sets the delta pair to `(+0x60, 0)`, moves `+0x40` by `+0x60` and tests the
/// anchor; the high branch transitions to `0x80358F90`.
///
/// # Original
/// - Ghidra: `FUN_800c5c90` at `0x800C5C90` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5c90_FUN_800c5c90.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x6c) + 0x18))
///   (param_1 + 0x6c,&DAT_80358f90);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40`; may call [`d_line_mng_mov_frm_leftlower`] or transition.
///
/// # Safety
/// `obj+0x38..obj+0x70` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_execute_state_corner_side_line(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let zero = read_u32(W38_F_6844);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).unk_44();
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).unk_40();
    let speed = line_mng.unk_60();
    line_mng.set_unk_38(speed);
    crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).set_unk_3c( zero);
    line_mng.set_unk_40(line_mng.unk_40() + speed);
    let half = read_f32(W38_F_6818);
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                w38_transition(obj, 0x8035_8F90);
            }
        } else {
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).set_unk_44( saved_y);
        crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).set_unk_38( crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).unk_60());
        crate::game::layouts::RecDLineMngExecuteStateCornerSideLineObj::at(obj as usize).set_unk_3c( read_u32(W38_F_6844));
    }
}

// ---------------------------------------------------------------------------
// 0x800C5D70
// ---------------------------------------------------------------------------

/// Enters the first sheared eave at the upper x edge.
///
/// Clamps `+0x40`, writes the angle `0xD333` and folds the horizontal run into
/// `+0x44` through the double slope at `-0x67C0`.
///
/// # Original
/// - Ghidra: `FUN_800c5d70` at `0x800C5D70` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5d70_FUN_800c5d70.c`
/// - observed: `dVar2 = *(double *)(unaff_r2 + -0x67c0); ... *(float *)
///   (param_1 + 0x44) = (float)((double)(*(float *)(param_1 + 0x54) - fVar1)
///   + dVar2 * (double)(*(float *)(param_1 + 0x40) - *(float *)
///   (param_1 + 0x50)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - the widened arithmetic is literal.
pub unsafe fn d_line_mng_initialize_state_left30_left(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let slope = read_f64(W41_D_67C0);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xd333);
    let base = line_mng.unk_54() - half;
    let run = line_mng.unk_40() - line_mng.unk_50();
    line_mng.set_unk_44((base as f64 + slope * run as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C5F80
// ---------------------------------------------------------------------------

/// Enters the second sheared eave at the upper x edge.
///
/// Same store set as [`d_line_mng_initialize_state_left30_left`]; the only difference is the
/// `-0x6800` half-extent used in the base term.
///
/// # Original
/// - Ghidra: `FUN_800c5f80` at `0x800C5F80` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5f80_FUN_800c5f80.c`
/// - observed: `fVar1 = *(float *)(unaff_r2 + -0x6800);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_left30_right(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let slope = read_f64(W41_D_67C0);
    let half = read_f32(W38_F_6800);
    line_mng.set_unk_64(0xd333);
    let base = line_mng.unk_54() - half;
    let run = line_mng.unk_40() - line_mng.unk_50();
    line_mng.set_unk_44((base as f64 + slope * run as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C6190
// ---------------------------------------------------------------------------

/// Enters the first mirrored sheared eave at the upper x edge.
///
/// Writes the angle `0xACCC` and subtracts the double-slope term.
///
/// # Original
/// - Ghidra: `FUN_800c6190` at `0x800C6190` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6190_FUN_800c6190.c`
/// - observed: `*(float *)(param_1 + 0x44) = (float)((double)*(float *)
///   (param_1 + 0x54) - dVar1 * (double)(*(float *)(param_1 + 0x40) -
///   *(float *)(param_1 + 0x50)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_right30_left(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let slope = read_f64(W41_D_67C0);
    line_mng.set_unk_64(0xaccc);
    let run = line_mng.unk_40() - line_mng.unk_50();
    line_mng.set_unk_44((line_mng.unk_54() as f64 - slope * run as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C63A0
// ---------------------------------------------------------------------------

/// Enters the second mirrored sheared eave at the upper x edge.
///
/// All-single variant: subtracts the `-0x6800` half-extent and a
/// `-0x6804`-scaled run instead of the double slope.
///
/// # Original
/// - Ghidra: `FUN_800c63a0` at `0x800C63A0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c63a0_FUN_800c63a0.c`
/// - observed: `*(float *)(param_1 + 0x44) = (*(float *)(param_1 + 0x54) -
///   fVar1) - fVar2 * (*(float *)(param_1 + 0x40) - *(float *)
///   (param_1 + 0x50));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_right30_right(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_x_to_target_span(obj);
    let half = read_f32(W38_F_6800);
    let slope = read_f32(W41_F_6804);
    line_mng.set_unk_64(0xaccc);
    line_mng.set_unk_44((line_mng.unk_54() - half) - slope * (line_mng.unk_40() - line_mng.unk_50()));
}

// ---------------------------------------------------------------------------
// 0x800C65B0
// ---------------------------------------------------------------------------

/// Enters the first sheared eave at the high y edge.
///
/// Clamps `+0x44`, writes the angle `0xECCC` and derives `+0x40` from the
/// anchor plus the `-0x6818` half-extent, minus the double-slope term.
///
/// # Original
/// - Ghidra: `FUN_800c65b0` at `0x800C65B0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c65b0_FUN_800c65b0.c`
/// - observed: `*(float *)(param_1 + 0x40) = (float)((double)(*(float *)
///   (param_1 + 0x50) + fVar1) - dVar2 * (double)(*(float *)
///   (param_1 + 0x54) - *(float *)(param_1 + 0x44)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_left60_up(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let slope = read_f64(W41_D_67C0);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_64(0xeccc);
    let rise = line_mng.unk_54() - line_mng.unk_44();
    line_mng.set_unk_40(((line_mng.unk_50() + half) as f64 - slope * rise as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C67D0
// ---------------------------------------------------------------------------

/// Enters the second sheared eave at the high y edge.
///
/// Uses the `-0x67B0` double as an extra anchor-x offset, then subtracts the
/// `-0x67C0` slope term.
///
/// # Original
/// - Ghidra: `FUN_800c67d0` at `0x800C67D0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c67d0_FUN_800c67d0.c`
/// - observed: `dVar2 = *(double *)(unaff_r2 + -0x67b0); ... *(float *)
///   (param_1 + 0x40) = (float)((double)(float)((double)*(float *)
///   (param_1 + 0x50) + dVar2) - dVar1 * (double)(*(float *)
///   (param_1 + 0x54) - *(float *)(param_1 + 0x44)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - the double narrowing in the anchor term is preserved literally.
pub unsafe fn d_line_mng_initialize_state_left60_down(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let offset = read_f64(W41_D_67B0);
    let slope = read_f64(W41_D_67C0);
    line_mng.set_unk_64(0xeccc);
    let anchor = (line_mng.unk_50() as f64 + offset) as f32;
    let rise = line_mng.unk_54() - line_mng.unk_44();
    line_mng.set_unk_40((anchor as f64 - slope * rise as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C69F0
// ---------------------------------------------------------------------------

/// Enters the mirrored sheared eave at the high y edge.
///
/// Same anchors as [`d_line_mng_initialize_state_left60_down`] with an additive slope term and the angle
/// `0x9333`.
///
/// # Original
/// - Ghidra: `FUN_800c69f0` at `0x800C69F0` (104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c69f0_FUN_800c69f0.c`
/// - observed: `*(undefined2 *)(param_1 + 100) = 0x9333; ... + dVar1 *
///   (double)(*(float *)(param_1 + 0x54) - *(float *)(param_1 + 0x44)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_right60_down(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let offset = read_f64(W41_D_67B0);
    let slope = read_f64(W41_D_67C0);
    line_mng.set_unk_64(0x9333);
    let anchor = (line_mng.unk_50() as f64 + offset) as f32;
    let rise = line_mng.unk_54() - line_mng.unk_44();
    line_mng.set_unk_40((anchor as f64 + slope * rise as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C6C10
// ---------------------------------------------------------------------------

/// Enters the second mirrored sheared eave at the high y edge.
///
/// The plain-anchor variant: adds the `-0x67C0` slope term to `+0x50` with no
/// extra offset and writes the angle `0x9333`.
///
/// # Original
/// - Ghidra: `FUN_800c6c10` at `0x800C6C10` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6c10_FUN_800c6c10.c`
/// - observed: `*(float *)(param_1 + 0x40) = (float)((double)*(float *)
///   (param_1 + 0x50) + dVar1 * (double)(*(float *)(param_1 + 0x54) -
///   *(float *)(param_1 + 0x44)));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Safety
/// `obj+0x38..obj+0x66` must be readable/writable.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_line_mng_initialize_state_right60_up(obj: usize) {
    let line_mng = DLineMng::at(obj);
    line_clamp_y_to_target_span(obj);
    let slope = read_f64(W41_D_67C0);
    line_mng.set_unk_64(0x9333);
    let rise = line_mng.unk_54() - line_mng.unk_44();
    line_mng.set_unk_40((line_mng.unk_50() as f64 + slope * rise as f64) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C5DF0
// ---------------------------------------------------------------------------

/// Advances the first sheared eave by one frame.
///
/// Steps `+0x40` by `+0x60 * (-0x67B8)`, shears the deltas by `-0x6804` and
/// re-derives `+0x44`; on contact it restores the saved x/y words, otherwise
/// it looks the border point up and transitions to the matching line type.
///
/// # Original
/// - Ghidra: `FUN_800c5df0` at `0x800C5DF0` (396 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c5df0_FUN_800c5df0.c`
/// - observed: `iVar7 = FUN_800c18b0(); ... fVar1 = *(float *)(param_1 +
///   0x50) + *(float *)(unaff_r2 + -0x6818); iVar7 = FUN_800c17a0();`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40`, `+0x44` and possibly `+0x50`; calls the
/// contact query, [`d_line_mng_get_line_unit_no`], [`d_line_mng_mov_frm_leftlower`] or the `+0x6C` transition.
///
/// # Safety
/// `obj+0x38..obj+0x70` must be readable/writable.
///
/// # Confidence
/// medium - the arithmetic is literal but the `FUN_800c17a0` operands were
/// dropped by the export; the border point is an inference.
pub unsafe fn d_line_mng_execute_state_left30_left(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateLeft30LeftObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateLeft30LeftObj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(slope * step);
    line_mng.set_unk_40(x);
    line_mng.set_unk_44((line_mng.unk_54() - half) + slope * (x - line_mng.unk_50()));
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                let border_x = anchor_x + half;
                // unknown: the export prints `FUN_800c17a0()` with no operands.
                // inferred: the border point `(border_x, +0x54)` is queried.
                let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(border_x as f64, line_mng.unk_54() as f64));
                if kind == 8 {
                    line_mng.set_unk_50(border_x);
                    w38_transition(obj, 0x8035_9050);
                } else if kind == 10 {
                    line_mng.set_unk_50(border_x);
                    w38_transition(obj, 0x8035_90D0);
                } else {
                    w38_transition(obj, W41_STATE_DEFAULT);
                }
            }
        } else {
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateLeft30LeftObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateLeft30LeftObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(slope2 * step2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C6000
// ---------------------------------------------------------------------------

/// Advances the second sheared eave by one frame.
///
/// Same shape as [`d_line_mng_execute_state_left30_left`] with the `-0x6800` half-extent in the y
/// formula; the low-x contact branch retries [`d_line_mng_mov_frm_rightupper`] and the
/// high-x branch looks up the border and transitions to type 9 or 11.
///
/// # Original
/// - Ghidra: `FUN_800c6000` at `0x800C6000` (400 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6000_FUN_800c6000.c`
/// - observed: `fVar4 = *(float *)(unaff_r2 + -0x6800); ... fVar1 =
///   *(float *)(param_1 + 0x50) - *(float *)(unaff_r2 + -0x6818);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_left30_left`], with the type-9/type-11 transitions
/// `0x80359010`/`0x80359090`.
///
/// # Safety
/// As [`d_line_mng_execute_state_left30_left`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_left30_right(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateLeft30RightObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateLeft30RightObj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    let half_y = read_f32(W38_F_6800);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(slope * step);
    line_mng.set_unk_40(x);
    line_mng.set_unk_44((line_mng.unk_54() - half_y) + slope * (x - line_mng.unk_50()));
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            let border_x = anchor_x - half;
            // unknown: the export prints `FUN_800c17a0()` with no operands.
            // inferred: the border point `(border_x, +0x54)` is queried.
            let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(border_x as f64, line_mng.unk_54() as f64));
            if kind == 9 {
                line_mng.set_unk_50(border_x);
                w38_transition(obj, 0x8035_9010);
            } else if kind == 0xb {
                line_mng.set_unk_50(border_x);
                w38_transition(obj, 0x8035_9090);
            } else {
                w38_transition(obj, W41_STATE_DEFAULT);
            }
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateLeft30RightObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateLeft30RightObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(step2 * slope2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C6200
// ---------------------------------------------------------------------------

/// Advances the third sheared eave by one frame.
///
/// Negates the `+0x3C` shear and subtracts the run from `+0x54`; on contact
/// it restores the saved words, otherwise it looks the border up and
/// transitions on type 8 or 10.
///
/// # Original
/// - Ghidra: `FUN_800c6200` at `0x800C6200` (412 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6200_FUN_800c6200.c`
/// - observed: `*(float *)(param_1 + 0x3c) = -(fVar1 * fVar4); ... uVar2 =
///   *(undefined4 *)(param_1 + 0x54);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_left30_left`]; the type-8/type-10 branches also re-store `+0x54`.
///
/// # Safety
/// As [`d_line_mng_execute_state_left30_left`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_right30_left(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(-(slope * step));
    line_mng.set_unk_40(x);
    line_mng.set_unk_44(line_mng.unk_54() - slope * (x - line_mng.unk_50()));
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                let saved_limit = crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).unk_54();
                let border_x = anchor_x + half;
                // unknown: the export prints `FUN_800c17a0()` with no operands.
                // inferred: the border point `(border_x, +0x54)` is queried.
                let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(border_x as f64, line_mng.unk_54() as f64));
                if kind == 8 {
                    line_mng.set_unk_50(border_x);
                    crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).set_unk_54( saved_limit);
                    w38_transition(obj, 0x8035_9050);
                } else if kind == 10 {
                    line_mng.set_unk_50(border_x);
                    crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).set_unk_54( saved_limit);
                    w38_transition(obj, 0x8035_90D0);
                } else {
                    w38_transition(obj, W41_STATE_DEFAULT);
                }
            }
        } else {
            crate::platform::in_frame(0x800C_4E50, || d_line_mng_mov_frm_leftupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateRight30LeftObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(-(slope2 * step2));
    }
}

// ---------------------------------------------------------------------------
// 0x800C6410
// ---------------------------------------------------------------------------

/// Advances the fourth sheared eave by one frame.
///
/// Mirrors [`d_line_mng_execute_state_left30_right`] with a negated `+0x3C` and a subtractive run; the
/// low-x branch retries [`d_line_mng_mov_frm_rightlower`] and the high-x branch transitions on
/// type 9 or 11.
///
/// # Original
/// - Ghidra: `FUN_800c6410` at `0x800C6410` (416 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6410_FUN_800c6410.c`
/// - observed: `*(float *)(param_1 + 0x44) = (*(float *)(param_1 + 0x54) -
///   fVar4) - fVar1 * (fVar6 - *(float *)(param_1 + 0x50));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_left30_left`]; the type-11 branch also re-stores `+0x54`.
///
/// # Safety
/// As [`d_line_mng_execute_state_left30_left`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_right30_right(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).unk_40();
    let x = line_mng.unk_40() + step;
    let half_y = read_f32(W38_F_6800);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_38(step);
    line_mng.set_unk_3c(-(slope * step));
    line_mng.set_unk_40(x);
    line_mng.set_unk_44((line_mng.unk_54() - half_y) - slope * (x - line_mng.unk_50()));
    if w41_line_contact(obj) == 0 {
        let anchor_x = line_mng.unk_50();
        if !(line_mng.unk_40() < anchor_x) {
            if half + anchor_x <= line_mng.unk_40() {
                crate::platform::in_frame(0x800C_4D50, || d_line_mng_mov_frm_rightlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            let saved_limit = crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).unk_54();
            let border_x = anchor_x - half;
            // unknown: the export prints `FUN_800c17a0()` with no operands.
            // inferred: the border point `(border_x, +0x54)` is queried.
            let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(border_x as f64, line_mng.unk_54() as f64));
            if kind == 9 {
                line_mng.set_unk_50(border_x);
                w38_transition(obj, 0x8035_9010);
            } else if kind == 0xb {
                line_mng.set_unk_50(border_x);
                crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).set_unk_54( saved_limit);
                w38_transition(obj, 0x8035_9090);
            } else {
                w38_transition(obj, W41_STATE_DEFAULT);
            }
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateRight30RightObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_38(step2);
        line_mng.set_unk_3c(-(slope2 * step2));
    }
}

// ---------------------------------------------------------------------------
// 0x800C6630
// ---------------------------------------------------------------------------

/// Advances the first y-sheared eave by one frame.
///
/// Steps `+0x44` by `+0x60 * (-0x67B8)` instead of `+0x40`, shears the deltas
/// by `-0x6804` and derives `+0x40` from `+0x50` plus the `-0x6818` half and
/// the `-0x67C0` slope; transitions on type 13 or 14.
///
/// # Original
/// - Ghidra: `FUN_800c6630` at `0x800C6630` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6630_FUN_800c6630.c`
/// - observed: `fVar6 = *(float *)(param_1 + 0x44) + fVar5; ... fVar1 =
///   *(float *)(param_1 + 0x54) - *(float *)(unaff_r2 + -0x6818);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the delta pair, `+0x44`, `+0x40` and possibly `+0x54`; may call
/// [`d_line_mng_mov_frm_rightupper`] or transition to `0x80359150`/`0x80359190`.
///
/// # Safety
/// `obj+0x38..obj+0x70` must be readable/writable.
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_left60_up(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateLeft60UpObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateLeft60UpObj::at(obj as usize).unk_40();
    let y = line_mng.unk_44() + step;
    let slope_d = read_f64(W41_D_67C0);
    let half = read_f32(W38_F_6818);
    line_mng.set_unk_3c(step);
    line_mng.set_unk_38(slope * step);
    line_mng.set_unk_44(y);
    let anchor_x = line_mng.unk_50() + half;
    let rise = line_mng.unk_54() - y;
    line_mng.set_unk_40((anchor_x as f64 - slope_d * rise as f64) as f32);
    if w41_line_contact(obj) == 0 {
        let limit = line_mng.unk_54();
        let y = line_mng.unk_44();
        let border_y = limit - half;
        if y < border_y {
            // observed 0x800C6704..6718: the lookup point is `(+0x50, limit - 16)`.
            let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(line_mng.unk_50() as f64, border_y as f64));
            if kind == 0xd {
                line_mng.set_unk_54(border_y);
                w38_transition(obj, 0x8035_9150);
            } else if kind == 0xe {
                line_mng.set_unk_54(border_y);
                w38_transition(obj, 0x8035_9190);
            } else {
                w38_transition(obj, W41_STATE_DEFAULT);
            }
        } else if y >= limit {
            crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateLeft60UpObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateLeft60UpObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_3c(step2);
        line_mng.set_unk_38(slope2 * step2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C6850
// ---------------------------------------------------------------------------

/// Advances the second y-sheared eave by one frame.
///
/// Adds the `-0x67B0` double to the anchor x before applying the `-0x67C0`
/// slope; transitions on type 12 or 15.
///
/// # Original
/// - Ghidra: `FUN_800c6850` at `0x800C6850` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6850_FUN_800c6850.c`
/// - observed: `dVar8 = *(double *)(unaff_r2 + -0x67b0); ... (float)((double)
///   (float)((double)*(float *)(param_1 + 0x50) + dVar8) - dVar7 * ...`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_left60_up`] with the `0x80359110`/`0x803591D0` transitions.
///
/// # Safety
/// As [`d_line_mng_execute_state_left60_up`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_left60_down(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let offset = read_f64(W41_D_67B0);
    let step = line_mng.unk_60() * read_f32(W41_F_67B8);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateLeft60DownObj::at(obj as usize).unk_44();
    let y = line_mng.unk_44() + step;
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateLeft60DownObj::at(obj as usize).unk_40();
    let slope_d = read_f64(W41_D_67C0);
    line_mng.set_unk_3c(step);
    line_mng.set_unk_38(slope * step);
    line_mng.set_unk_44(y);
    let anchor_x = (line_mng.unk_50() as f64 + offset) as f32;
    let rise = line_mng.unk_54() - y;
    line_mng.set_unk_40((anchor_x as f64 - slope_d * rise as f64) as f32);
    if w41_line_contact(obj) == 0 {
        let half = read_f32(W38_F_6818);
        let limit = line_mng.unk_54();
        if !(line_mng.unk_44() < limit - half) {
            if limit <= line_mng.unk_44() {
                let border_y = limit + half;
                // unknown: the export prints `FUN_800c17a0()` with no operands.
                // inferred: the border point `(+0x50, border_y)` is queried.
                let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(line_mng.unk_50() as f64, border_y as f64));
                if kind == 0xc {
                    line_mng.set_unk_54(border_y);
                    w38_transition(obj, 0x8035_9110);
                } else if kind == 0xf {
                    line_mng.set_unk_54(border_y);
                    w38_transition(obj, 0x8035_91D0);
                } else {
                    w38_transition(obj, W41_STATE_DEFAULT);
                }
            }
        } else {
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67B8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateLeft60DownObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateLeft60DownObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_3c(step2);
        line_mng.set_unk_38(slope2 * step2);
    }
}

// ---------------------------------------------------------------------------
// 0x800C6A70
// ---------------------------------------------------------------------------

/// Advances the third y-sheared eave by one frame.
///
/// Same shape as [`d_line_mng_execute_state_left60_down`] but with the `-0x67A8` speed scale, a negated
/// `+0x38` and an additive slope term.
///
/// # Original
/// - Ghidra: `FUN_800c6a70` at `0x800C6A70` (416 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6a70_FUN_800c6a70.c`
/// - observed: `fVar4 = *(float *)(param_1 + 0x60) * *(float *)(unaff_r2 +
///   -0x67a8); ... *(float *)(param_1 + 0x38) = -(fVar1 * fVar4);`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_left60_down`].
///
/// # Safety
/// As [`d_line_mng_execute_state_left60_up`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_right60_down(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let offset = read_f64(W41_D_67B0);
    let step = line_mng.unk_60() * read_f32(W41_F_67A8);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateRight60DownObj::at(obj as usize).unk_44();
    let y = line_mng.unk_44() + step;
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateRight60DownObj::at(obj as usize).unk_40();
    let slope_d = read_f64(W41_D_67C0);
    line_mng.set_unk_3c(step);
    line_mng.set_unk_38(-(slope * step));
    line_mng.set_unk_44(y);
    let anchor_x = (line_mng.unk_50() as f64 + offset) as f32;
    let rise = line_mng.unk_54() - y;
    line_mng.set_unk_40((anchor_x as f64 + slope_d * rise as f64) as f32);
    if w41_line_contact(obj) == 0 {
        let half = read_f32(W38_F_6818);
        let limit = line_mng.unk_54();
        if !(line_mng.unk_44() < limit - half) {
            if limit <= line_mng.unk_44() {
                let border_y = limit + half;
                // unknown: the export prints `FUN_800c17a0()` with no operands.
                // inferred: the border point `(+0x50, border_y)` is queried.
                let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(line_mng.unk_50() as f64, border_y as f64));
                if kind == 0xc {
                    line_mng.set_unk_54(border_y);
                    w38_transition(obj, 0x8035_9110);
                } else if kind == 0xf {
                    line_mng.set_unk_54(border_y);
                    w38_transition(obj, 0x8035_91D0);
                } else {
                    w38_transition(obj, W41_STATE_DEFAULT);
                }
            }
        } else {
            crate::platform::in_frame(0x800C_4D50, || d_line_mng_mov_frm_rightlower(obj, obj + DLineMng::OFFSET_UNK_50, 0));
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67A8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateRight60DownObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateRight60DownObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_3c(step2);
        line_mng.set_unk_38(-(slope2 * step2));
    }
}

// ---------------------------------------------------------------------------
// 0x800C6C80
// ---------------------------------------------------------------------------

/// Advances the fourth y-sheared eave by one frame.
///
/// Same shape as [`d_line_mng_execute_state_right60_down`] without the `-0x67B0` anchor offset; the
/// low-y branch retries [`d_line_mng_mov_frm_leftupper`] and the high-y branch transitions on
/// type 13 or 14.
///
/// # Original
/// - Ghidra: `FUN_800c6c80` at `0x800C6C80` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6c80_FUN_800c6c80.c`
/// - observed: `*(float *)(param_1 + 0x40) = (float)((double)*(float *)
///   (param_1 + 0x50) + dVar7 * (double)(*(float *)(param_1 + 0x54) -
///   fVar5));`
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_execute_state_right60_down`] with the `0x80359150`/`0x80359190` transitions.
///
/// # Safety
/// As [`d_line_mng_execute_state_left60_up`].
///
/// # Confidence
/// medium - literals are faithful, the lookup operands are inferred.
pub unsafe fn d_line_mng_execute_state_right60_up(obj: usize) {
    let line_mng = DLineMng::at(obj);
    let slope = read_f32(W41_F_6804);
    let saved_y = crate::game::layouts::RecDLineMngExecuteStateRight60UpObj::at(obj as usize).unk_44();
    let step = line_mng.unk_60() * read_f32(W41_F_67A8);
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateRight60UpObj::at(obj as usize).unk_40();
    let y = line_mng.unk_44() + step;
    let slope_d = read_f64(W41_D_67C0);
    line_mng.set_unk_3c(step);
    line_mng.set_unk_38(-(slope * step));
    line_mng.set_unk_44(y);
    let rise = line_mng.unk_54() - y;
    line_mng.set_unk_40((line_mng.unk_50() as f64 + slope_d * rise as f64) as f32);
    if w41_line_contact(obj) == 0 {
        let half = read_f32(W38_F_6818);
        let limit = line_mng.unk_54();
        if !(line_mng.unk_44() < limit - half) {
            if limit <= line_mng.unk_44() {
                crate::platform::in_frame(0x800C_4E50, || d_line_mng_mov_frm_leftupper(obj, obj + DLineMng::OFFSET_UNK_50, 0));
            }
        } else {
            let border_y = limit - half;
            // unknown: the export prints `FUN_800c17a0()` with no operands.
            // inferred: the border point `(+0x50, border_y)` is queried.
            let kind = crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(line_mng.unk_50() as f64, border_y as f64));
            if kind == 0xd {
                line_mng.set_unk_54(border_y);
                w38_transition(obj, 0x8035_9150);
            } else if kind == 0xe {
                line_mng.set_unk_54(border_y);
                w38_transition(obj, 0x8035_9190);
            } else {
                w38_transition(obj, W41_STATE_DEFAULT);
            }
        }
    } else {
        let step2 = line_mng.unk_60() * read_f32(W41_F_67A8);
        let slope2 = read_f32(W41_F_6804);
        crate::game::layouts::RecDLineMngExecuteStateRight60UpObj::at(obj as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateRight60UpObj::at(obj as usize).set_unk_44( saved_y);
        line_mng.set_unk_3c(step2);
        line_mng.set_unk_38(-(slope2 * step2));
    }
}

// ---------------------------------------------------------------------------
// 0x800C7550
// ---------------------------------------------------------------------------

/// Forwards two arguments to the shared dispatcher `0x802DCBFC`, duplicating
/// the second in the third slot.
///
/// # Original
/// - Ghidra: `FUN_800c7550` at `0x800C7550` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c7550_FUN_800c7550.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: duplicated into the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does; this body has no other statements.
///
/// # Safety
/// `first + 0x18` must hold the three-word dispatch descriptor and the
/// dispatched slot must be callable with `(second, second, first)`.
///
/// # Confidence
/// high - the argument duplication is literal and [`interface_call3`] resolves
/// the `+0x18` descriptor.
pub unsafe fn s_f_state_id_c_d_line_mng_c_execute_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0x18, second, first);
}

// ---------------------------------------------------------------------------
// 0x800C7580
// ---------------------------------------------------------------------------

/// Second copy of the `0x802DCBFC` forwarding wrapper at [`s_f_state_id_c_d_line_mng_c_execute_state`].
///
/// # Original
/// - Ghidra: `FUN_800c7580` at `0x800C7580` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c7580_FUN_800c7580.c`
/// - observed: `FUN_802dcbfc(param_2,param_2,param_1);`
///
/// # Arguments
/// - `first`: value passed in the third callee slot.
/// - `second`: duplicated into the first and second callee slots.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x802DCBFC` does.
///
/// # Safety
/// Same contract as [`s_f_state_id_c_d_line_mng_c_execute_state`].
///
/// # Confidence
/// high - the argument duplication is literal.
pub unsafe fn s_f_state_id_c_d_line_mng_c_initialize_state(first: u32, second: u32) {
    interface_call3::<u32>(first as usize, second, 0xc, second, first);
}

// ---------------------------------------------------------------------------
// 0x800C8860
// ---------------------------------------------------------------------------

/// Releases one object through the shared descriptor helper, then frees it
/// when the caller asked for that.
///
/// The helper is always run while the pointer is non-null; the optional free
/// only runs for a positive second argument, which is why the helper is told
/// not to free on its own.
///
/// # Original
/// - Ghidra: `FUN_800c8860` at `0x800C8860` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c8860_FUN_800c8860.c`
/// - observed: `if ((param_1 != 0) && (FUN_8015f800(param_1,0), 0 < param_2))`
///   `FUN_802b9280(param_1);` then `return param_1;`.
///
/// # Arguments
/// - `this`: object to release, may be zero.
/// - `free_count`: positive to free `this` after the release.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Runs `0x8015F800(this, 0)`; may free `this`.
///
/// # Safety
/// `this` must be null or a live descriptor object; it must not be used again
/// after a positive `free_count`.
///
/// # Confidence
/// high - the guard, the comma expression and both calls are literal.
pub unsafe fn s_f_state_id_c_d_line_mng_c_dt(this: usize, free_count: i32) -> usize {
    if this != 0 {
        platform::call2(W59_DESCRIPTOR_RELEASE, this as u32, 0);
        if free_count > 0 {
            platform::call1(W59_FREE, this as u32);
        }
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C12B0
// ---------------------------------------------------------------------------

/// Copies the lift actor's two position words into a caller buffer.
///
/// # Original
/// - Ghidra: `FUN_800c12b0` at `0x800C12B0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c12b0_FUN_800c12b0.c`
/// - observed: `uVar1 = *(undefined4 *)(param_2 + 0x44); *param_1 =
///   *(undefined4 *)(param_2 + 0x40); param_1[1] = uVar1;`.
///
/// # Arguments
/// - `out`: two-word destination.
/// - `actor`: lift actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes 8 bytes at `out`.
///
/// # Safety
/// `out` must provide 8 writable bytes; `actor+0x40..actor+0x48` readable.
///
/// # Confidence
/// high - two loads and two stores, nothing else.
pub unsafe fn d_line_mng_get_pos(out: usize, actor: usize) {
    crate::game::layouts::RecDLineMngGetPosOut::at(out as usize).set_x( crate::game::layouts::RecDLineMngGetPosActor::at(actor as usize).unk_40());
    crate::game::layouts::RecDLineMngGetPosOut::at(out as usize).set_y( crate::game::layouts::RecDLineMngGetPosActor::at(actor as usize).unk_44());
}

// ---------------------------------------------------------------------------
// 0x800C1510
// ---------------------------------------------------------------------------

/// Stores a signed speed into the actor's `+0x60`, negating it when the
/// `+0x68` byte is set.
///
/// # Original
/// - Ghidra: `FUN_800c1510` at `0x800C1510` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1510_FUN_800c1510.c`
/// - observed: `if (*(char *)(param_2 + 0x68) != '\0') { param_1 = -param_1; }
///   *(float *)(param_2 + 0x60) = (float)param_1;`.
///
/// # Arguments
/// - `value`: speed read from the `f1` register (the export prints it as a
///   `double` argument).
/// - `actor`: lift actor.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x60`.
///
/// # Safety
/// `actor+0x60` writable and `actor+0x68` readable.
///
/// # Confidence
/// high - the flag test, the negation and the store are literal.
pub unsafe fn d_line_mng_set_base_speed(value: f32, actor: usize) {
    let line_mng = DLineMng::at(actor);
    let signed = if line_mng.unk_68() != 0 {
        -value
    } else {
        value
    };
    line_mng.set_unk_60(signed);
}

// ---------------------------------------------------------------------------
// 0x800C6E20
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(8, -8)` corner offset.
///
/// Builds the two-float delta from `r2-0x6800`/`r2-0x67A4` on the stack and
/// forwards it, with `f1` = the `r2-0x6800` value, to `0x800C3A10`.
///
/// # Original
/// - Ghidra: `FUN_800c6e20` at `0x800C6E20` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6e20_FUN_800c6e20.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6800); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x67a4); FUN_800c3a10(param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
/// - `_heading`: unused; the original loads the `8.0f` at `r2-0x6800`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// `0x800C3A10` writes `+0x40`, `+0x44`, `+0x58` and `+0x5C`, and adjusts
/// `+0x40`/`+0x44` by the heading.
///
/// # Safety
/// `obj` must be a live line object with `+0x50..+0x64` readable/writable.
///
/// # Confidence
/// high - the pair, the `f1` constant and the call are literal.
pub unsafe fn d_line_mng_initialize_state_circle(obj: usize, _heading: f32) {
    // observed: `lfs f1,-0x6800(r2)` before the call; the incoming `f1` is
    // not used.
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_6800), read_f32(W71_F_67A4)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_6800), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C6F00
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(16, -16)` corner offset.
///
/// # Original
/// - Ghidra: `FUN_800c6f00` at `0x800C6F00` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6f00_FUN_800c6f00.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6818); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x679c); FUN_800c3a10(param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
/// - `_heading`: unused; the original loads the `16.0f` at `r2-0x6818`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// medium - the pair and the call are literal; the heading is a live-in `f1`.
pub unsafe fn d_line_mng_initialize_state_circle2x2_leftup(obj: usize, _heading: f32) {
    // observed: `lfs f1,-0x6818(r2)` before the call; the incoming `f1` is
    // not used.
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_6818), read_f32(W71_F_679C)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_6818), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C6F60
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(0, -16)` offset and the literal `16.0f`
/// heading.
///
/// # Original
/// - Ghidra: `FUN_800c6f60` at `0x800C6F60` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6f60_FUN_800c6f60.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6844); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x679c); FUN_800c3a10((double)*(float *)
///   (unaff_r2 + -0x6818),param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - pair and heading are both literal `r2` loads.
pub unsafe fn d_line_mng_initialize_state_circle2x2_rightup(obj: usize) {
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_6844), read_f32(W71_F_679C)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_6818), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C6FC0
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(16, 0)` offset.
///
/// # Original
/// - Ghidra: `FUN_800c6fc0` at `0x800C6FC0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6fc0_FUN_800c6fc0.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6818); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x6844); FUN_800c3a10(param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
/// - `_heading`: unused; the original loads the `16.0f` at `r2-0x6818`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// medium - the pair and the call are literal; the heading is a live-in `f1`.
pub unsafe fn d_line_mng_initialize_state_circle2x2_left_down(obj: usize, _heading: f32) {
    // observed: `lfs f1,-0x6818(r2)` before the call; the incoming `f1` is
    // not used.
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_6818), read_f32(W71_F_6844)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_6818), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C7020
// ---------------------------------------------------------------------------

/// Re-seeds one dLineMng state at the anchor itself `(0, 0)` with the literal
/// `16.0f` heading.
///
/// # Original
/// - Ghidra: `FUN_800c7020` at `0x800C7020` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c7020_FUN_800c7020.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6844); local_4 =
///   local_8; FUN_800c3a10((double)*(float *)(unaff_r2 + -0x6818),param_1,
///   &local_8);`.
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`]; the delta is zero so only the heading offset moves the
/// endpoint.
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - both pair words are the same `0.0f` load and the heading is literal.
pub unsafe fn d_line_mng_initialize_state_circle2x2_right_down(obj: usize) {
    let zero = read_f32(W71_F_6844);
    let delta = crate::platform::GuestLocal::new( [zero, zero]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_6818), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C7080
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(0, -32)` offset and the literal `32.0f`
/// heading.
///
/// # Original
/// - Ghidra: `FUN_800c7080` at `0x800C7080` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c7080_FUN_800c7080.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6844); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x6794); FUN_800c3a10((double)*(float *)
///   (unaff_r2 + -0x67e8),param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - pair and heading are both literal `r2` loads.
pub unsafe fn d_line_mng_initialize_state_circle4x4_rightup(obj: usize) {
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_6844), read_f32(W71_F_6794)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_67E8), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C70E0
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(32, -32)` corner offset.
///
/// # Original
/// - Ghidra: `FUN_800c70e0` at `0x800C70E0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c70e0_FUN_800c70e0.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x67e8); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x6794); FUN_800c3a10(param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
/// - `_heading`: unused; the original loads the `32.0f` at `r2-0x67E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - the pair, the `f1` constant and the call are literal.
pub unsafe fn d_line_mng_initialize_state_circle4x4_left_up(obj: usize, _heading: f32) {
    // observed: `lfs f1,-0x67e8(r2)` before the call; the incoming `f1` is
    // not used.
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_67E8), read_f32(W71_F_6794)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_67E8), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C7140
// ---------------------------------------------------------------------------

/// Seeds one dLineMng state with a `(32, 0)` offset.
///
/// # Original
/// - Ghidra: `FUN_800c7140` at `0x800C7140` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c7140_FUN_800c7140.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x67e8); local_4 =
///   *(undefined4 *)(unaff_r2 + -0x6844); FUN_800c3a10(param_1,&local_8);`.
///
/// # Arguments
/// - `obj`: line object.
/// - `_heading`: unused; the original loads the `32.0f` at `r2-0x67E8`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - the pair, the `f1` constant and the call are literal.
pub unsafe fn d_line_mng_initialize_state_circle4x4_left_down(obj: usize, _heading: f32) {
    // observed: `lfs f1,-0x67e8(r2)` before the call; the incoming `f1` is
    // not used.
    let delta = crate::platform::GuestLocal::new( [read_f32(W71_F_67E8), read_f32(W71_F_6844)]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_67E8), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C71A0
// ---------------------------------------------------------------------------

/// Re-seeds one dLineMng state at the anchor `(0, 0)` with the literal
/// `32.0f` heading.
///
/// # Original
/// - Ghidra: `FUN_800c71a0` at `0x800C71A0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c71a0_FUN_800c71a0.c`
/// - observed: `local_8 = *(undefined4 *)(unaff_r2 + -0x6844); local_4 =
///   local_8; FUN_800c3a10((double)*(float *)(unaff_r2 + -0x67e8),param_1,
///   &local_8);`.
///
/// # Arguments
/// - `obj`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// As [`d_line_mng_initialize_state_circle2x2_right_down`].
///
/// # Safety
/// As [`d_line_mng_initialize_state_circle`].
///
/// # Confidence
/// high - both pair words are the same `0.0f` load and the heading is literal.
pub unsafe fn d_line_mng_initialize_state_circle4x4_right_down(obj: usize) {
    let zero = read_f32(W71_F_6844);
    let delta = crate::platform::GuestLocal::new( [zero, zero]);
    let seed = crate::platform::guest_fn!(W71_LINE_SEED, fn(f32, u32, u32));
    seed(read_f32(W71_F_67E8), obj as u32, delta.as_ptr() as u32);
}

// ---------------------------------------------------------------------------
// 0x800C0D70
// ---------------------------------------------------------------------------

/// Builds the lift actor object with its two interface sub-objects.
///
/// The object (`r3`) gets an `0x802DC9A0` header, the vtable
/// `0x80316BD8` at `+0x6C` and a five-pointer descriptor block at
/// `+0x70..+0x7C`. Two `0x8015FC90` interface records follow (`+0x88` and
/// `+0xC4`), each preceded by its own descriptor block, and the finished object
/// is published through `0x802DCDAC`.
///
/// # Original
/// - Ghidra: `FUN_800c0d70` at `0x800C0D70` (264 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c0d70_FUN_800c0d70.c`
/// - observed: `iVar1 = FUN_802dcd60();`, the `FUN_802dc9a0(iVar1,
///   &DAT_8007f800,FUN_80006df0,8,7);` header, the ten `+0x6C..+0x84` stores,
///   the two `FUN_8015fc90` calls and `FUN_802dcdac(iVar1);`.
/// - Removed: the modelled `_savegpr_22` prologue call (`0x802DCD60`) and the modelled
///   `_restgpr_22` epilogue call (`0x802DCDAC`).
///   `this` is the incoming `r3`.
///
/// # Arguments
/// - `this`: the object returned by the allocator (`r3`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates and initialises one object of roughly `0xEC` bytes.
///
/// # Safety
/// `this` must be a writable object of roughly `0xEC` bytes.
///
/// # Confidence
/// high - every store, vtable and call is literal.
pub unsafe fn d_line_mng_construct(this: usize) {
    let line_mng = DLineMng::at(this);
    platform::call5(
        W85_HEADER_INIT,
        this as u32,
        W85_HEADER_ARG as u32,
        W85_ELEMENT_CTOR as u32,
        8,
        7,
    );
    line_mng.set_unk_6c(W85_VT_80316BD8 as u32);
    line_mng.set_unk_70(W85_VT_80316C48 as u32);
    line_mng.set_unk_74(W85_DESC_802FEAF8 as u32);
    line_mng.set_unk_78(W85_VT_80316C78 as u32);
    line_mng.set_unk_7c(W85_VT_80316C90 as u32);
    line_mng.set_unk_80(this as u32);
    line_mng.set_unk_84(0);
    platform::call4(
        W85_IFACE_INIT,
        (this + DLineMng::OFFSET_UNK_88) as u32,
        (this + DLineMng::OFFSET_UNK_74) as u32,
        (this + DLineMng::OFFSET_UNK_78) as u32,
        W84_TYPE_INFO as u32,
    );
    line_mng.set_unk_ac(W85_VT_80316C48 as u32);
    line_mng.set_unk_70(W85_VT_80316C18 as u32);
    line_mng.set_unk_b0(W85_DESC_802FEAF8 as u32);
    line_mng.set_unk_b4(W85_VT_80316C78 as u32);
    line_mng.set_unk_b8(W85_VT_80316C90 as u32);
    line_mng.set_unk_bc(this as u32);
    line_mng.set_unk_c0(0);
    platform::call4(
        W85_IFACE_INIT,
        (this + DLineMng::OFFSET_UNK_C4) as u32,
        (this + DLineMng::OFFSET_UNK_B0) as u32,
        (this + DLineMng::OFFSET_UNK_B4) as u32,
        W84_TYPE_INFO as u32,
    );
    line_mng.set_unk_ac(W85_VT_80316C18 as u32);
    line_mng.set_unk_e8((this + DLineMng::OFFSET_UNK_70) as u32);
    line_mng.set_unk_6c(W85_VT_80316B98 as u32);
}

// ---------------------------------------------------------------------------
// 0x800C1070 / 0x800C10B0
// ---------------------------------------------------------------------------

/// Unlinks a lift object and frees it when the caller owns it.
///
/// Identical twin of [`s_f_state_c_d_line_mng_c_dt`]: the free only runs for a non-null object
/// and a positive ownership flag, and the object pointer is returned so the
/// call can be chained.
///
/// # Original
/// - Ghidra: `FUN_800c1070` at `0x800C1070` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1070_FUN_800c1070.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }
///   return param_1;`.
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `owned`: positive when the object must also be freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Frees the allocation when `owned > 0`.
///
/// # Safety
/// `this` must be a live allocation when non-null.
///
/// # Confidence
/// medium - the guard and the store are literal; `0x802B9280` is printed with
/// no arguments, so only its first slot (the object) is supplied.
pub unsafe fn s_f_state_fct_c_d_line_mng_c_dt(this: usize, owned: i32) -> usize {
    if this != 0 && owned > 0 {
        platform::call1(W71_DELETE_ONE, this as u32);
    }
    this
}

/// Identical twin of [`s_f_state_fct_c_d_line_mng_c_dt`].
///
/// # Original
/// - Ghidra: `FUN_800c10b0` at `0x800C10B0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c10b0_FUN_800c10b0.c`
/// - observed: `if ((param_1 != 0) && (0 < param_2)) { FUN_802b9280(); }
///   return param_1;`.
///
/// # Arguments
/// - `this`: object to release; may be null.
/// - `owned`: positive when the object must also be freed.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Frees the allocation when `owned > 0`.
///
/// # Safety
/// `this` must be a live allocation when non-null.
///
/// # Confidence
/// medium - same body as [`s_f_state_fct_c_d_line_mng_c_dt`], same dropped-argument caveat.
pub unsafe fn s_f_state_c_d_line_mng_c_dt(this: usize, owned: i32) -> usize {
    if this != 0 && owned > 0 {
        platform::call1(W71_DELETE_ONE, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800C1230
// ---------------------------------------------------------------------------

/// Copies the lift position into its previous-position fields once the tile is
/// settled.
///
/// While `+0x67` is clear the object's virtual `+0x10` method is called and
/// `+0x40`/`+0x44` are copied to `+0x48`/`+0x4C`.
///
/// # Original
/// - Ghidra: `FUN_800c1230` at `0x800C1230` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1230_FUN_800c1230.c`
/// - observed: `if (*(char *)(param_1 + 0x67) == '\0') {`,
///   `(**(code **)(*(int *)(param_1 + 0x6c) + 0x10))();`,
///   `*(undefined4 *)(param_1 + 0x48) = *(undefined4 *)(param_1 + 0x40);` and
///   the `+0x4C`/`+0x44` twin.
///
/// # Arguments
/// - `this`: lift actor with its vtable at `+0x6C`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call and two word copies.
///
/// # Safety
/// `this + 0x6C` must hold a live vtable whose `+0x10` slot takes the object in
/// `r3`.
///
/// # Confidence
/// medium - the guard and both copies are literal; the export prints the
/// virtual call without arguments, but the receiver is still live in `r3`.
pub unsafe fn d_line_mng_move(this: usize) {
    let line_mng = DLineMng::at(this);
    if line_mng.unk_67() == 0 {
        // observed 0x800C1250: `lwzu r12,0x6c(r3)` leaves `r3 = this + 0x6C`,
        // the embedded state object, as the receiver.
        let vtable = line_mng.unk_6c() as usize;
        platform::call1(read_u32(vtable + 0x10) as usize, (this + DLineMng::OFFSET_UNK_6C) as u32);
        line_mng.set_unk_48(crate::game::layouts::RecDLineMngMoveThis::at(this as usize).unk_40());
        line_mng.set_unk_4c(crate::game::layouts::RecDLineMngMoveThis::at(this as usize).unk_44());
    }
}

// ---------------------------------------------------------------------------
// 0x800C1810
// ---------------------------------------------------------------------------

/// Clears the lift interpolation block and fills its second half from the
/// shared bias table.
///
/// The first six words at `+0x00..+0x18` become `0.0f`. The eight-word table at
/// `0x80359440` is seeded on first use from `-0.1f`/`0.1f` and then copied into
/// `+0x18..+0x34`, so the whole `0x38`-byte block is defined afterwards.
///
/// # Original
/// - Ghidra: `FUN_800c1810` at `0x800C1810` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1810_FUN_800c1810.c`
/// - observed: `uVar2 = *(undefined4 *)(unaff_r2 + -0x6844);`, the
///   `do { *puVar3 = uVar2; puVar3[1] = uVar2; puVar3 = puVar3 + 2; }
///   while (puVar3 < param_1 + 6);` loop, the `r13-0x56F0` flag arm that seeds
///   `DAT_80359440..DAT_8035945c`, and the second copy loop up to
///   `param_1 + 0xe`.
///
/// # Arguments
/// - `this`: start of the fourteen-word block.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `0x38` bytes at `this`; on first use also writes the eight global
/// seed words and their flag byte.
///
/// # Safety
/// `this` must be writable through `+0x37`.
///
/// # Confidence
/// high - both loops, the flag byte and all eight seed values are literal.
pub unsafe fn d_line_mng_init_term_ck_pos(this: usize) {
    let zero = read_u32(W71_F_6844);
    let mut cursor = this;
    while cursor < this + DLineMng::OFFSET_UNK_18 {
        crate::game::layouts::RecDLineMngInitTermCkPosCursor::at(cursor as usize).set_unk_0( zero);
        DLineMng::at(cursor as usize).set_unk_4(zero);
        cursor += 8;
    }
    if read_u8(W85_G_SEED_FLAG) == 0 {
        let negative = read_u32(W85_F_6814);
        let positive = read_u32(W85_F_6810);
        write_u32(W85_SEED_TABLE, negative);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_4( positive);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_8( positive);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_c( positive);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_10( negative);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_14( negative);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_18( positive);
        crate::game::layouts::GlbW85SeedTableAt80359440::at(W85_SEED_TABLE as usize).set_unk_1c( negative);
        write_u8(W85_G_SEED_FLAG, 1);
    }
    let mut source = W85_SEED_TABLE;
    while cursor < this + DLineMng::OFFSET_UNK_38 {
        crate::game::layouts::RecDLineMngInitTermCkPosCursor::at(cursor as usize).set_unk_0( read_u32(source));
        DLineMng::at(cursor as usize).set_unk_4(crate::game::layouts::RecDLineMngInitTermCkPosSource::at(source as usize).unk_4());
        cursor += 8;
        source += 8;
    }
}

// ---------------------------------------------------------------------------
// 0x800C10F0
// ---------------------------------------------------------------------------

/// Initialises an arm of the lift object and publishes its start point.
///
/// The interpolation block at `+0x00..+0x37` is reset through
/// [`d_line_mng_init_term_ck_pos`], then `+0x38`/`+0x3C` become `0.0f`, the start point is
/// copied into `+0x40..+0x4C`, the speed goes to `+0x60`, and two grid-snapped
/// coordinates are derived from the `-0x6848` step into `+0x50`/`+0x54`.
/// The mode bytes at `+0x66`/`+0x67`/`+0x69` are written and the object
/// transitions to state `0x80358E10`.
///
/// # Original
/// - Ghidra: `FUN_800c10f0` at `0x800C10F0` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c10f0_FUN_800c10f0.c`
/// - observed: `*(undefined1 *)(param_2 + 0x69) = param_4;`, the
///   `FUN_800c1810();` call, the `+0x38`/`+0x3C` word stores, the four
///   `+0x40..+0x4C` float copies, `*(float *)(param_2 + 0x60) = (float)param_1;`
///   and the two `fVar3 * (float)(CONCAT44(0x43300000,...) - dVar5)` stores.
///
/// # Arguments
/// - `speed`: value stored at `+0x60` (arrives in `f1`).
/// - `this`: lift arm object.
/// - `point`: address of the two-float start point.
/// - `mode`: byte stored at `+0x69`.
/// - `variant`: byte stored at `+0x66`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x00..+0x69` of `this` and calls the `+0x6C` transition slot.
///
/// # Safety
/// `this` must be writable for `0x6A` bytes and `point` readable for eight.
///
/// # Confidence
/// medium - every store is literal; the single argument of `0x800C1810` is not
/// printed by Ghidra and is inferred to be `this` because the call empties the
/// block immediately below the fields this body fills.
pub unsafe fn d_line_mng_init(speed: f64, this: usize, point: usize, mode: u8, variant: u8) {
    let line_mng = DLineMng::at(this);
    line_mng.set_unk_69(mode);
    crate::platform::guest_fn!(0x800C_1810usize, fn(usize))(this);
    let start_x = MVec2::at(point).x();
    let start_y = MVec2::at(point).y();
    let step = read_f32(W93_F_6848);
    let zero = read_u32(W71_F_6844);
    crate::game::layouts::RecDLineMngInitThis::at(this as usize).set_unk_38(zero);
    crate::game::layouts::RecDLineMngInitThis::at(this as usize).set_unk_3c(zero);
    line_mng.set_unk_40(start_x);
    line_mng.set_unk_44(start_y);
    crate::game::layouts::RecDLineMngInitThis::at(this as usize).set_unk_48(start_x);
    crate::game::layouts::RecDLineMngInitThis::at(this as usize).set_unk_4c(start_y);
    line_mng.set_unk_60(speed as f32);
    line_mng.set_unk_64(0);
    line_mng.set_unk_66(variant);
    line_mng.set_unk_68(0);
    // observed: `(int)(fVar1 / fVar3)` then `fVar3 * (float)(double)`, i.e. a
    // truncating snap to the `-0x6848` grid; the `r2-0x6840` `2^52` bias is the
    // usual `0x43300000` signed-int conversion constant.
    let snap = |coordinate: f32| {
        let cells = coordinate / step;
        // fctiwz produces the negative integer limit for a NaN.
        let whole = if cells.is_nan() {
            i32::MIN
        } else {
            cells as i32
        };
        step * whole as f32
    };
    line_mng.set_unk_50(snap(start_x));
    line_mng.set_unk_54(snap(start_y));
    w38_transition(this, 0x8035_8E10);
    line_mng.set_unk_67(0);
}

// ---------------------------------------------------------------------------
// 0x800C2030
// ---------------------------------------------------------------------------

/// Runs the shared line test at zero distance and returns its result.
///
/// `0x800C2030` only materialises the `f1` argument: it loads the block's zero
/// float (`r2-0x6844`) and forwards its own `r3`..`r6` untouched, which is why
/// Ghidra prints the call as taking one argument. The body keeps that shape by
/// declaring the same four integer arguments as [`line_segment_test_write_contact`] and forwarding
/// them unchanged.
///
/// # Original
/// - Ghidra: `FUN_800c2030` at `0x800C2030` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2030_FUN_800c2030.c`
/// - observed: `void FUN_800c2030(void)` whose whole body is
///   `FUN_800c1e90((double)*(float *)(unaff_r2 + -0x6844));`.
///
/// # Arguments
/// - `this`: line object (forwarded in `r3`).
/// - `point`, `a`, `b`: forwarded unchanged in `r4`..`r6`.
///
/// # Returns
/// The [`line_segment_test_write_contact`] result; `0x800C2160`/`0x800C2220` both test it in `r3`.
///
/// # Side effects
/// Whatever [`line_segment_test_write_contact`] does on a hit.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`]; the three forwarded pointers must be valid.
///
/// # Confidence
/// medium - the single float argument is literal, and the pass-through of
/// `r4`..`r6` is inferred from the shared callee's argument count.
pub unsafe fn d_line_mng_width_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8 = (x, y - f2), f1 = r2-0x6844, f2 = r2-0x6818.
    let slack = read_f32(W38_F_6818);
    let probe = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - slack]);
    let target = probe.as_ptr() as usize;
    crate::platform::in_frame(0x800C_1E90, || line_segment_test_write_contact(this, point, a, b, target, read_f32(W38_F_6844), slack))
}

// ---------------------------------------------------------------------------
// 0x800C2070
// ---------------------------------------------------------------------------

/// Runs the shared line test with the `-0x680C` distance limit.
///
/// On a hit it transitions the line object through its `+0x6C` interface to the
/// `0x80358E90` state record. Both the transition and the test are the same as
/// the rest of the ladder (see [`w38_transition`]).
///
/// # Original
/// - Ghidra: `FUN_800c2070` at `0x800C2070` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2070_FUN_800c2070.c`
/// - observed: `iVar1 = FUN_800c1e90((double)*(float *)(unaff_r2 + -0x680c));`
///   and `(**(code **)(*(int *)(param_1 + 0x6c) + 0x18))(param_1 + 0x6c,
///   &DAT_80358e90);` under `if (iVar1 != 0)`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`line_segment_test_write_contact`].
///
/// # Returns
/// The [`line_segment_test_write_contact`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`], plus a live `this+0x6C` interface.
///
/// # Confidence
/// medium - the limit, the call and the transition are literal; the forwarded
/// pointers are inferred as in [`d_line_mng_width_cross_chk`].
pub unsafe fn d_line_mng_line0_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8 = (x, y - f2), f1 = r2-0x680C, f2 = r2-0x6818.
    let slack = read_f32(W38_F_6818);
    let probe = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - slack]);
    let target = probe.as_ptr() as usize;
    let hit = crate::platform::in_frame(0x800C_1E90, || line_segment_test_write_contact(this, point, a, b, target, read_f32(W98_F_680C), slack));
    if hit != 0 {
        w38_transition(this, 0x8035_8E90);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2160
// ---------------------------------------------------------------------------

/// Runs [`d_line_mng_width_cross_chk`] and enters the `0x80358FD0` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c2160` at `0x800C2160` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2160_FUN_800c2160.c`
/// - observed: `iVar1 = FUN_800c2030();` then the `param_1 + 0x6c` transition to
///   `&DAT_80358fd0` under `if (iVar1 != 0)`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`d_line_mng_width_cross_chk`].
///
/// # Returns
/// The [`d_line_mng_width_cross_chk`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`d_line_mng_width_cross_chk`].
///
/// # Confidence
/// medium - the call and the transition are literal; `0x800C2030`'s argument
/// list is dropped by the export, so the forwarding is inferred.
pub unsafe fn d_line_mng_line3h_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    let hit = crate::platform::in_frame(0x800C_2030, || d_line_mng_width_cross_chk(this, point, a, b));
    if hit != 0 {
        w38_transition(this, 0x8035_8FD0);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2220
// ---------------------------------------------------------------------------

/// Runs [`d_line_mng_width_cross_chk`] and enters the `0x80358F10` state on a hit.
///
/// Identical to [`d_line_mng_line3h_cross_chk`] except for the state record.
///
/// # Original
/// - Ghidra: `FUN_800c2220` at `0x800C2220` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2220_FUN_800c2220.c`
/// - observed: `iVar1 = FUN_800c2030();` then the `param_1 + 0x6c` transition to
///   `&DAT_80358f10`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`d_line_mng_width_cross_chk`].
///
/// # Returns
/// The [`d_line_mng_width_cross_chk`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`d_line_mng_width_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_line3h_cross_chk`].
pub unsafe fn d_line_mng_line4_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    let hit = crate::platform::in_frame(0x800C_2030, || d_line_mng_width_cross_chk(this, point, a, b));
    if hit != 0 {
        w38_transition(this, 0x8035_8F10);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C22E0
// ---------------------------------------------------------------------------

/// Runs the shared line test with the `-0x6804` distance limit.
///
/// Enters the `0x80359010` state record on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c22e0` at `0x800C22E0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c22e0_FUN_800c22e0.c`
/// - observed: `iVar1 = FUN_800c1e90((double)*(float *)(unaff_r2 + -0x6804));`
///   then the `param_1 + 0x6c` transition to `&DAT_80359010`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`line_segment_test_write_contact`].
///
/// # Returns
/// The [`line_segment_test_write_contact`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - the limit, the call and the transition are literal; the forwarded
/// pointers are inferred as in [`d_line_mng_width_cross_chk`].
pub unsafe fn d_line_mng_line7_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8 = (x, y - f2), f1 = r2-0x6804, f2 = r2-0x6818.
    let slack = read_f32(W38_F_6818);
    let probe = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - slack]);
    let target = probe.as_ptr() as usize;
    let hit = crate::platform::in_frame(0x800C_1E90, || line_segment_test_write_contact(this, point, a, b, target, read_f32(W98_F_6804), slack));
    if hit != 0 {
        w38_transition(this, 0x8035_9010);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C24F0
// ---------------------------------------------------------------------------

/// Runs the shared line test with the `-0x67F8` distance limit.
///
/// Enters the `0x80359110` state record on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c24f0` at `0x800C24F0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c24f0_FUN_800c24f0.c`
/// - observed: `iVar1 = FUN_800c1e90((double)*(float *)(unaff_r2 + -0x67f8));`
///   then the `param_1 + 0x6c` transition to `&DAT_80359110`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`line_segment_test_write_contact`].
///
/// # Returns
/// The [`line_segment_test_write_contact`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - the limit, the call and the transition are literal; the forwarded
/// pointers are inferred as in [`d_line_mng_width_cross_chk`].
pub unsafe fn d_line_mng_line_b_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8 = (x + f2, y - r2-0x6818), f1 = r2-0x67F8,
    // f2 = r2-0x6800.
    let slack = read_f32(W38_F_6800);
    let probe = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x() + slack, MVec2::at(point).y() - read_f32(W38_F_6818)]);
    let target = probe.as_ptr() as usize;
    let hit = crate::platform::in_frame(0x800C_1E90, || line_segment_test_write_contact(this, point, a, b, target, read_f32(W98_F_67F8), slack));
    if hit != 0 {
        w38_transition(this, 0x8035_9110);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2610
// ---------------------------------------------------------------------------

/// Runs the shared line test with the `-0x67F4` distance limit.
///
/// Enters the `0x80359190` state record on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c2610` at `0x800C2610` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2610_FUN_800c2610.c`
/// - observed: `iVar1 = FUN_800c1e90((double)*(float *)(unaff_r2 + -0x67f4));`
///   then the `param_1 + 0x6c` transition to `&DAT_80359190`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`line_segment_test_write_contact`].
///
/// # Returns
/// The [`line_segment_test_write_contact`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - the limit, the call and the transition are literal; the forwarded
/// pointers are inferred as in [`d_line_mng_width_cross_chk`].
pub unsafe fn d_line_mng_line_d_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8 = (x + f2, y), f1 = r2-0x67F4, f2 = r2-0x6800.
    let slack = read_f32(W38_F_6800);
    let probe = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x() + slack, MVec2::at(point).y()]);
    let target = probe.as_ptr() as usize;
    let hit = crate::platform::in_frame(0x800C_1E90, || line_segment_test_write_contact(this, point, a, b, target, read_f32(W98_F_67F4), slack));
    if hit != 0 {
        w38_transition(this, 0x8035_9190);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C6E70
// ---------------------------------------------------------------------------

/// Advances the line one slide step and rolls the move back on a contact.
///
/// The three words `+0x40`, `+0x44` and `+100` are saved, the slide integrator
/// `0x800C4F50` runs with the `-0x6800`/`-0x67A0` factors, and the contact query
/// `0x800C18B0` is asked whether the swept segment hit anything. On a hit the
/// saved position and angle are restored and the two direction components
/// `+0x38`/`+0x3C` are negated, i.e. the line bounces back along its axis.
///
/// # Original
/// - Ghidra: `FUN_800c6e70` at `0x800C6E70` (140 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c6e70_FUN_800c6e70.c`
/// - observed: the three `+0x44`/`+0x40`/`+100` reads, the
///   `FUN_800c4f50((double)*(float *)(unaff_r2 + -0x6800),
///   (double)*(float *)(unaff_r2 + -0x67a0))` call, `iVar4 = FUN_800c18b0(param_1)`,
///   and the restore-plus-negate block under `if (iVar4 != 0)`.
/// - observed: `0x800C4F50`'s third argument is dropped by the export; it is the
///   line object itself, which the caller already holds in `r3`.
///
/// # Arguments
/// - `this`: line object.
///
/// # Returns
/// Nothing (the export declares `void`).
///
/// # Side effects
/// Moves the line through the slide call, then restores `+0x40`, `+0x44` and
/// `+100` and negates `+0x38`/`+0x3C` when a contact was reported.
///
/// # Safety
/// `this..this+0x67` must be readable/writable and both callees must be live.
///
/// # Confidence
/// medium - every load, store and call is literal; the pass-through of `this`
/// as the slide's third argument is inferred from the shared `r3`.
pub unsafe fn d_line_mng_execute_state_circle(this: usize) {
    let line_mng = DLineMng::at(this);
    let saved_z = crate::game::layouts::RecDLineMngExecuteStateCircleThis::at(this as usize).unk_44();
    let saved_x = crate::game::layouts::RecDLineMngExecuteStateCircleThis::at(this as usize).unk_40();
    let saved_angle = line_mng.unk_64();
    call2_f64_ptr(
        W98_LINE_SLIDE,
        read_f32(W38_F_6800) as f64,
        read_f32(W98_F_67A0) as f64,
        this as u32,
    );
    if platform::call1(W98_LINE_CONTACT, this as u32) != 0 {
        crate::game::layouts::RecDLineMngExecuteStateCircleThis::at(this as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngExecuteStateCircleThis::at(this as usize).set_unk_44( saved_z);
        line_mng.set_unk_64(saved_angle);
        line_mng.set_unk_38(-line_mng.unk_38());
        line_mng.set_unk_3c(-line_mng.unk_3c());
    }
}

// ---------------------------------------------------------------------------
// 0x800C1C80
// ---------------------------------------------------------------------------

/// Tests a segment against the reference point and returns the intercept.
///
/// Both endpoints are re-based on the reference pair, then the body rejects the
/// segment unless it crosses the reference x axis, computes its slope/intercept
/// with [`d_line_mng_line_cross_slope_check`], and reports a hit when the intercept (`local_38`, not
/// the slope) lies in the `-0x6814..(-0x6810 + limit)` window and
/// [`d_line_mng_line_cross_range_check`] confirms the y span.
///
/// # Original
/// - Ghidra: `FUN_800c1c80` at `0x800C1C80` (400 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1c80_FUN_800c1c80.c`
/// - observed: the two `param_3`/`param_4` rebases, the five-way crossing guard,
///   `iVar6 = FUN_800c19e0(param_3,param_4,auStack_34,&local_38);`, the
///   `-0x6814`/`-0x6810 + param_1` window on `local_38` and the
///   `FUN_800c1a40(...)` confirmation.
/// - observed: the `GQR0`/`ldexpf` guards around the `param_2` pair are the
///   paired-single load format; the pair is treated as two `f32` like every
///   other point read in this object.
///
/// # Arguments
/// - `limit`: `param_1`, widened to `f64` for the intercept window.
/// - `reference`: address of the `[x, y]` reference pair.
/// - `p`, `q`: addresses of the two segment endpoints (rewritten in place).
/// - `out`: address of the single-float intercept output.
///
/// # Returns
/// `1` when the segment crosses the reference axis inside the window, else `0`.
///
/// # Side effects
/// Rewrites both endpoint pairs relative to `reference` and, on a hit, stores the
/// intercept at `out`.
///
/// # Safety
/// `reference`, `p`, `q` must be readable/writable for eight bytes and `out` for
/// four.
///
/// # Confidence
/// medium - every rebase, guard and store is literal; the `local_38` output is
/// the intercept by [`d_line_mng_line_cross_slope_check`]'s documented argument order, and the pair
/// load is assumed to be plain `f32`.
pub unsafe fn d_line_mng_line_cross_chk2(
    limit: f32,
    reference: usize,
    p: usize,
    q: usize,
    out: usize,
) -> u32 {
    let d_line_mng_line_cross_slope_check =
        crate::platform::guest_fn!(0x800C_19E0usize, fn(usize, usize, usize, usize) -> u32);
    let d_line_mng_line_cross_range_check =
        crate::platform::guest_fn!(0x800C_1A40usize, fn(f64, f64, f64) -> u32);
    let m_vec2 = MVec2::at(p);
    let m_vec2_view = MVec2::at(q);
    let zero = read_f32(W38_F_6844);
    let rx = MVec2::at(reference).x();
    let ry = MVec2::at(reference).y();

    let px = m_vec2.x() - rx;
    let py = m_vec2.y() - ry;
    m_vec2.set_x(px);
    m_vec2.set_y(py);

    let qx = m_vec2_view.x() - rx;
    let qy = m_vec2_view.y() - ry;
    m_vec2_view.set_x(qx);
    m_vec2_view.set_y(qy);

    // observed: the crossing guard rejects vertical and same-side segments.
    let px = m_vec2.x();
    if px == zero || qx == zero || (!(px < zero && qx < zero) && !(px >= zero && qx >= zero)) {
        let slope = crate::platform::GuestLocal::<f32>::at_frame_unwritten(0xc, 0f32);
        let intercept = crate::platform::GuestLocal::<f32>::at_frame_unwritten(8, 0f32);
        let non_vertical = d_line_mng_line_cross_slope_check(
            p,
            q,
            (slope.as_mut_ptr() as *mut f32) as usize,
            (intercept.as_mut_ptr() as *mut f32) as usize,
        );
        if non_vertical == 0 {
            // observed: vertical segment - q.x must be zero and q.y is the
            // candidate when it lies in `0..limit`.
            let qy_value = m_vec2_view.y() as f64;
            if m_vec2_view.x() == zero && qy_value >= zero as f64 && qy_value < limit as f64 {
                write_f32(out, m_vec2_view.y());
                return 1;
            }
        } else {
            let value = *intercept as f64;
            let lower = read_f32(W102_F_6814) as f64;
            let upper = (read_f32(W38_F_6810) + limit) as f32 as f64;
            if value >= lower
                && value <= upper
                && d_line_mng_line_cross_range_check(
                    m_vec2.y() as f64,
                    m_vec2_view.y() as f64,
                    value,
                ) != 0
            {
                write_f32(out, value as f32);
                return 1;
            }
        }
        0
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800C1F20
// ---------------------------------------------------------------------------

/// Runs [`d_line_mng_line_cross_chk2`] on the half-extent-adjusted query point and writes the
/// contact into the line object.
///
/// The query pair is offset by `-0x6818` on x and `-0x6818` on y (the export
/// really is asymmetric: `+` on x, `-` on y), the two segment endpoints are
/// copied verbatim, and on a hit the adjusted x and the shifted intercept go to
/// `+0x40`/`+0x44` while the raw query pair goes to `+0x50`/`+0x54`. The final
/// guard flips the line through [`d_line_mng_change_dir`] when `+0x3C`/`+0x60` straddle
/// zero.
///
/// # Original
/// - Ghidra: `FUN_800c1f20` at `0x800C1F20` (260 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1f20_FUN_800c1f20.c`
/// - observed: `local_1c = param_2[1] - *(float *)(-0x6818);`,
///   `local_20 = *param_2 + *(float *)(-0x6818);`,
///   `iVar4 = FUN_800c1c80(&local_20,&local_28,&local_30,local_38);` and the
///   four `+0x40`/`+0x44`/`+0x50`/`+0x54` stores under `if (iVar4 != 0)`.
/// - observed: `local_38[0] = local_38[0] + local_1c;` sits between the `+0x40`
///   and `+0x44` stores.
///
/// # Arguments
/// - `this`: line object (`+0x40`/`+0x44` contact point, `+0x50`/`+0x54` query).
/// - `point`: address of the `[x, y]` query pair.
/// - `a`, `b`: addresses of the two segment endpoints.
/// - `limit`: `param_1`, forwarded to [`d_line_mng_line_cross_chk2`].
///
/// # Returns
/// The [`d_line_mng_line_cross_chk2`] result.
///
/// # Side effects
/// Writes the contact/query fields and may flip the line through
/// [`d_line_mng_change_dir`].
///
/// # Safety
/// All three point pointers must be readable for eight bytes, `this` writable
/// through `+0x60`, and the flip helper live.
///
/// # Confidence
/// medium - every offset, store and guard is literal; the incoming `limit` is a
/// forwarded float register the export does not print for this function.
pub unsafe fn d_line_mng_height_cross_chk(
    this: usize,
    point: usize,
    a: usize,
    b: usize,
    limit: f32,
) -> u32 {
    let m_vec2 = MVec2::at(point);
    let line_mng = DLineMng::at(this);
    let half = read_f32(W38_F_6818);
    let query_x = m_vec2.x() + half;
    let query_y = m_vec2.y() - half;

    let mut query = crate::platform::GuestLocal::new( [query_x, query_y]);
    let mut first = crate::platform::GuestLocal::new( [MVec2::at(a).x(), MVec2::at(a).y()]);
    let mut second = crate::platform::GuestLocal::new( [MVec2::at(b).x(), MVec2::at(b).y()]);
    let mut contact = crate::platform::GuestLocal::new( [0f32; 1]);

    // observed 0x800C1F28: `f1` is the `r2-0x6818` half extent loaded at entry
    // and still live at `bl 0x800C1C80`; the incoming `f1` is not used.
    let _ = limit;
    let hit = crate::platform::in_frame(0x800C_1C80, || d_line_mng_line_cross_chk2(
        half,
        query.as_mut_ptr() as usize,
        first.as_mut_ptr() as usize,
        second.as_mut_ptr() as usize,
        contact.as_mut_ptr() as usize,
    ));
    if hit != 0 {
        line_mng.set_unk_40(query[0]);
        // observed 0x800C1FAC: the y is re-read from the query slot.
        contact[0] += query[1];
        line_mng.set_unk_44(contact[0]);
        line_mng.set_unk_50(m_vec2.x());
        line_mng.set_unk_54(m_vec2.y());

        let zero = read_f32(W38_F_6844);
        if line_mng.unk_3c() < zero {
            if line_mng.unk_60() > zero {
                d_line_mng_change_dir(this);
            }
        } else if line_mng.unk_60() < zero {
            d_line_mng_change_dir(this);
        }
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C20F0
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x6808`/`-0x6818` pair and enters the
/// `0x80358ED0` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c20f0` at `0x800C20F0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c20f0_FUN_800c20f0.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x6808),(double)*(float *)
///   (-0x6818));` then the `param_1 + 0x6c` transition to `&DAT_80358ed0` under
///   `if (iVar1 != 0)`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal; the four forwarded
/// registers are inferred from the shared callee.
pub unsafe fn d_line_mng_line1_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r4 (the point) as well.
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W102_F_6808) as f64,
        read_f32(W38_F_6818) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        point as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_8ED0);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C21C0
// ---------------------------------------------------------------------------

/// Runs [`d_line_mng_height_cross_chk`] and enters the `0x80358F90` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c21c0` at `0x800C21C0` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c21c0_FUN_800c21c0.c`
/// - observed: `iVar1 = FUN_800c1f20();` then the `param_1 + 0x6c` transition to
///   `&DAT_80358f90` under `if (iVar1 != 0)`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`d_line_mng_height_cross_chk`].
/// - `limit`: forwarded float register (`f1`).
///
/// # Returns
/// The [`d_line_mng_height_cross_chk`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`d_line_mng_height_cross_chk`].
///
/// # Confidence
/// medium - the call and the transition are literal; the callee's argument list
/// is dropped by the export, so the four registers and the float are inferred
/// from [`d_line_mng_height_cross_chk`]'s own body.
pub unsafe fn d_line_mng_line3v_cross_chk(this: usize, point: usize, a: usize, b: usize, limit: f32) -> u32 {
    let hit = crate::platform::in_frame(0x800C_1F20, || d_line_mng_height_cross_chk(this, point, a, b, limit));
    if hit != 0 {
        w38_transition(this, 0x8035_8F90);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2280
// ---------------------------------------------------------------------------

/// Runs [`d_line_mng_height_cross_chk`] and enters the `0x80358F50` state on a hit.
///
/// Identical to [`d_line_mng_line3v_cross_chk`] except for the state record.
///
/// # Original
/// - Ghidra: `FUN_800c2280` at `0x800C2280` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2280_FUN_800c2280.c`
/// - observed: `iVar1 = FUN_800c1f20();` then the transition to
///   `&DAT_80358f50`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to [`d_line_mng_height_cross_chk`].
/// - `limit`: forwarded float register (`f1`).
///
/// # Returns
/// The [`d_line_mng_height_cross_chk`] result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`d_line_mng_height_cross_chk`].
///
/// # Confidence
/// medium - same reasoning as [`d_line_mng_line3v_cross_chk`].
pub unsafe fn d_line_mng_line5_cross_chk(this: usize, point: usize, a: usize, b: usize, limit: f32) -> u32 {
    let hit = crate::platform::in_frame(0x800C_1F20, || d_line_mng_height_cross_chk(this, point, a, b, limit));
    if hit != 0 {
        w38_transition(this, 0x8035_8F50);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2360
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x6804`/`-0x6818` pair and enters the
/// `0x80359050` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c2360` at `0x800C2360` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2360_FUN_800c2360.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x6804),(double)*(float *)
///   (-0x6818));` then the transition to `&DAT_80359050`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal.
pub unsafe fn d_line_mng_line8_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8, the point with its y lowered by `W38_F_6800`.
    let lowered = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - read_f32(W38_F_6800)]);
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W98_F_6804) as f64,
        read_f32(W38_F_6818) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        lowered.as_ptr() as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_9050);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C23F0
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x67FC`/`-0x6818` pair and enters the
/// `0x80359090` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c23f0` at `0x800C23F0` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c23f0_FUN_800c23f0.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x67fc),(double)*(float *)
///   (-0x6818));` then the transition to `&DAT_80359090`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal.
pub unsafe fn d_line_mng_line9_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r4 (the point) as well.
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W102_F_67FC) as f64,
        read_f32(W38_F_6818) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        point as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_9090);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2460
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x67FC`/`-0x6818` pair and enters the
/// `0x803590D0` state on a hit.
///
/// Identical to [`d_line_mng_line9_cross_chk`] except for the state record.
///
/// # Original
/// - Ghidra: `FUN_800c2460` at `0x800C2460` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2460_FUN_800c2460.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x67fc),(double)*(float *)
///   (-0x6818));` then the transition to `&DAT_803590d0`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal.
pub unsafe fn d_line_mng_line_a_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8, the point with its y lowered by `W38_F_6800`.
    let lowered = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - read_f32(W38_F_6800)]);
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W102_F_67FC) as f64,
        read_f32(W38_F_6818) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        lowered.as_ptr() as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_90D0);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2580
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x67F8`/`-0x6800` pair and enters the
/// `0x80359150` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c2580` at `0x800C2580` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2580_FUN_800c2580.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x67f8),(double)*(float *)
///   (-0x6800));` then the transition to `&DAT_80359150`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal.
pub unsafe fn d_line_mng_line_c_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r1+8, the point with its y lowered by `W38_F_6818`.
    let lowered = crate::platform::GuestLocal::at_frame(8, [MVec2::at(point).x(), MVec2::at(point).y() - read_f32(W38_F_6818)]);
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W98_F_67F8) as f64,
        read_f32(W38_F_6800) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        lowered.as_ptr() as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_9150);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C2690
// ---------------------------------------------------------------------------

/// Runs the line test with the `-0x67F4`/`-0x6800` pair and enters the
/// `0x803591D0` state on a hit.
///
/// # Original
/// - Ghidra: `FUN_800c2690` at `0x800C2690` (108 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c2690_FUN_800c2690.c`
/// - observed: `FUN_800c1e90((double)*(float *)(-0x67f4),(double)*(float *)
///   (-0x6800));` then the transition to `&DAT_803591d0`.
///
/// # Arguments
/// - `this`: line object, whose `+0x6C` is the state interface.
/// - `point`, `a`, `b`: forwarded to `0x800C1E90`.
///
/// # Returns
/// The `0x800C1E90` result.
///
/// # Side effects
/// Stores the contact point on a hit and calls the `+0x18` transition slot.
///
/// # Safety
/// Same as [`line_segment_test_write_contact`].
///
/// # Confidence
/// medium - both limits and the transition are literal.
pub unsafe fn d_line_mng_line_e_cross_chk(this: usize, point: usize, a: usize, b: usize) -> u32 {
    // observed: r7 = r4 (the point) as well.
    let hit = crate::platform::guest_fn!(0x800C_1E90usize, fn(f64, f64, u32, u32, u32, u32, u32) -> u32)(
        read_f32(W98_F_67F4) as f64,
        read_f32(W38_F_6800) as f64,
        this as u32,
        point as u32,
        a as u32,
        b as u32,
        point as u32,
    );
    if hit != 0 {
        w38_transition(this, 0x8035_91D0);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800C18B0
// ---------------------------------------------------------------------------

/// Asks the line-type query about the seven `[x, y]` nodes of a line object.
///
/// The seven eight-byte nodes start at the object itself and end at `+0x38`.
/// Each pair is handed to [`d_line_mng_get_line_unit_no`] as two doubles. The first node whose
/// kind is `0x22` flips the line through [`d_line_mng_change_dir`] when `+0x69` is clear,
/// sets the `+0x6A` contact byte and returns `1`; no match returns `0`.
///
/// # Original
/// - Ghidra: `FUN_800c18b0` at `0x800C18B0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c18b0_FUN_800c18b0.c`
/// - observed: `uVar4 = param_1; do { iVar2 = FUN_800c17a0(); ... uVar4 = uVar4
///   + 8; } while (uVar4 < param_1 + 0x38);`, the `iVar2 == 0x22` test, the
///   `*(char *)(param_1 + 0x69) == '\0'` guard around `FUN_800c1780(param_1)`
///   and `*(undefined1 *)(param_1 + 0x6a) = 1;`.
/// - observed: the `GQR0` prologue is the paired-single load of each eight-byte
///   node as two floats; the two `f64` parameters of the callee are those two
///   values.
///
/// # Arguments
/// - `this`: line object; the seven nodes at `+0x00..+0x38`, the flip byte at
///   `+0x69`, the contact byte at `+0x6A`.
///
/// # Returns
/// `1` on a kind-`0x22` hit, `0` after the seventh node.
///
/// # Side effects
/// May flip the line and sets `+0x6A`; the query itself is read-only.
///
/// # Safety
/// `this + 0x00 .. this + 0x6B` must be readable and `+0x69`/`+0x6A` writable.
///
/// # Confidence
/// medium - the loop bounds, the kind test and the two writes are literal; the
/// per-node argument pair follows the `(double)*param_3, (double)param_3[1]`
/// call shape that [`d_line_mng_mov_to_rightupper`] spells out for the same callee.
pub unsafe fn d_line_mng_check_term(this: usize) -> u32 {
    let line_mng = DLineMng::at(this);
    let step = read_f32(W93_F_6848);
    let origin_x = line_mng.unk_40();
    let origin_y = line_mng.unk_44();
    // `fctiwz` gives the integer minimum for NaN; Rust casts NaN to zero.
    let truncate = |v: f32| if v.is_nan() { i32::MIN } else { v as i32 };
    let mut cursor = this;
    loop {
        // observed 0x800C18F4..0x800C1918: `fadds` origin+node, `fdivs` by the
        // grid step; 0x800C191C..0x800C1958 truncate to int32 with the signed
        // `xoris 0x8000` + `0x4330000080000000` bias and multiply back by the step.
        let xq = crate::platform::fadds(origin_x as f64, DLineMng::at(cursor).unk_0() as f64) as f32 / step;
        let yq = crate::platform::fadds(origin_y as f64, crate::game::layouts::RecDLineMngCheckTermCursor::at(cursor as usize).unk_4() as f64) as f32 / step;
        let x = crate::platform::fmuls(step as f64, (truncate(xq) as f32) as f64) as f64;
        let y = crate::platform::fmuls(step as f64, (truncate(yq) as f32) as f64) as f64;
        if crate::platform::in_frame(0x800C_17A0, || d_line_mng_get_line_unit_no(x, y)) == 0x22 {
            if line_mng.unk_69() == 0 {
                d_line_mng_change_dir(this);
            }
            line_mng.set_unk_6a(1);
            return 1;
        }
        cursor += 8;
        if cursor >= this + DLineMng::OFFSET_UNK_38 {
            return 0;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x800C1A90
// ---------------------------------------------------------------------------

/// Tests where a segment crosses the `limit` line, with an anchor-relative
/// window check.
///
/// Both endpoints are rebased on `anchor`, then handed to [`d_line_mng_line_cross_slope_check`]. For
/// a vertical pair the crossing is `x = b.x`; otherwise the slope/intercept
/// pair gives `t = intercept / (limit - slope)`. The crossing is accepted when
/// it lies between `r2-0x6814` and `r2-0x6810 + span` and the matching
/// coordinate span test ([`d_line_mng_line_cross_range_check`]) passes; on success the anchor is
/// added back and `1` is returned.
///
/// # Original
/// - Ghidra: `FUN_800c1a90` at `0x800C1A90` (484 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c1a90_FUN_800c1a90.c`
/// - observed: `iVar4 = FUN_800c19e0(param_4,param_5,&local_34,&local_38);`, the
///   `(double)*(float *)(unaff_r2 + -0x6844) <= dVar6` / `dVar6 < param_2`
///   vertical window, the
///   `(float)(param_1 - (double)local_34) == *(float *)(unaff_r2 + -0x6844)`
///   guard, `local_38 = local_38 / (float)(param_1 - (double)local_34);`, the
///   `-0x6814`/`-0x6810 + param_2` window and the two
///   `*param_6 = *param_6 + *param_3` exits.
/// - unknown: the export prints only two arguments for each `FUN_800c1a40`
///   call; the `f3` probe is the just-computed `out` coordinate.
///
/// # Arguments
/// - `limit`: slope of the probe line (`f1`).
/// - `span`: window width added to `r2-0x6810` and the vertical x bound (`f2`).
/// - `anchor`: `[x, y]` origin both endpoints are rebased on.
/// - `a`, `b`: `[x, y]` segment endpoints, rebased in place.
/// - `out`: `[x, y]` result pair, written in anchor-relative coordinates.
///
/// # Returns
/// `1` on a crossing, `0` otherwise.
///
/// # Side effects
/// Rewrites `a`, `b` and (on success) `out`.
///
/// # Safety
/// `anchor`, `a`, `b` and `out` must each be readable/writable for eight bytes.
///
/// # Confidence
/// medium - every branch, window and store is literal; the third `f3` argument
/// of the span test is dropped by the export and is inferred to be `out`.
pub unsafe fn d_line_mng_line_cross_chk1(
    limit: f64,
    span: f64,
    anchor: usize,
    a: usize,
    b: usize,
    out: usize,
) -> u32 {
    let m_vec2 = MVec2::at(anchor);
    let m_vec2_view = MVec2::at(a);
    let m_vec2_view_b = MVec2::at(b);
    let m_vec2_view_out = MVec2::at(out);
    let anchor_y = m_vec2.y();
    let anchor_x = m_vec2.x();
    m_vec2_view.set_x(m_vec2_view.x() - anchor_x);
    m_vec2_view.set_y(m_vec2_view.y() - anchor_y);
    m_vec2_view_b.set_x(m_vec2_view_b.x() - anchor_x);
    m_vec2_view_b.set_y(m_vec2_view_b.y() - anchor_y);

    let mut slope = crate::platform::GuestLocal::new( [0f32; 1]);
    let mut intercept = crate::platform::GuestLocal::new( [0f32; 1]);
    let non_vertical = d_line_mng_line_cross_slope_check(
        a,
        b,
        slope.as_mut_ptr() as usize,
        intercept.as_mut_ptr() as usize,
    );

    if !non_vertical {
        let bx = m_vec2_view_b.x();
        if read_f32(W38_F_6844) as f64 <= bx as f64 && (bx as f64) < span {
            m_vec2_view_out.set_x(bx);
            m_vec2_view_out.set_y((limit * bx as f64) as f32);
            let probe = m_vec2_view_out.y() as f64;
            if d_line_mng_line_cross_range_check(m_vec2_view.y() as f64, m_vec2_view_b.y() as f64, probe) != 0 {
                w106_shift_point(out, anchor);
                return 1;
            }
        }
        return 0;
    }

    let denominator = (limit - slope[0] as f64) as f32;
    if denominator == read_f32(W38_F_6844) {
        if intercept[0] != read_f32(W38_F_6844) {
            return 0;
        }
        m_vec2_view_out.set_x(m_vec2_view_b.x());
        m_vec2_view_out.set_y(m_vec2_view_b.y());
    } else {
        let value = intercept[0] / denominator;
        m_vec2_view_out.set_x(value);
        m_vec2_view_out.set_y((limit * value as f64) as f32);
    }

    let crossing = m_vec2_view_out.x();
    let upper = (read_f32(W38_F_6810) as f64 + span) as f32;
    if read_f32(W106_F_6814) <= crossing
        && crossing <= upper
        && d_line_mng_line_cross_range_check(m_vec2_view.x() as f64, m_vec2_view_b.x() as f64, crossing as f64) != 0
    {
        w106_shift_point(out, anchor);
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800C3A10
// ---------------------------------------------------------------------------

/// Places a line object at `+0x50/+0x54` plus an offset, then steps it.
///
/// The summed point is copied to `+0x58`/`+0x5C` and `+0x40`/`+0x44`; the
/// `+100` heading is then scaled by `r2-0x67E0` and both coordinates are moved
/// by `step * cos` and `step * sin`.
///
/// # Original
/// - Ghidra: `FUN_800c3a10` at `0x800C3A10` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c3a10_FUN_800c3a10.c`
/// - observed: `fVar6 = *(float *)(param_2 + 0x54) + param_3[1];`,
///   `fVar7 = *(float *)(param_2 + 0x50) + *param_3;`, the four
///   `+0x5c`/`+0x58`/`+0x40`/`+0x44` stores, `sVar1 = *(short *)(param_2 +
///   100)` and the two
///   `*(float *)(param_2 + 0x40) = *(float *)(param_2 + 0x40) + (float)(param_1 * dVar8)`
///   updates.
/// - observed: the `GQR3` blocks are the `s16`-to-single conversion; they are
///   reproduced as `i16 as f32`.
///
/// # Arguments
/// - `step`: distance moved along the heading (`f1`).
/// - `this`: line object.
/// - `offset`: address of the `[dx, dy]` float pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x58`, `+0x5C`, `+0x40` and `+0x44`.
///
/// # Safety
/// `this + 0x38 .. this + 0x60` must be writable and `offset` readable for
/// eight bytes.
///
/// # Confidence
/// medium - all five stores and both trig calls are literal; the fixed-point
/// prologue is reproduced as a cast (same reading as [`d_game_com_calc_xy`]).
pub unsafe fn d_line_mng_circle_nextpos_set(step: f64, this: usize, offset: usize) {
    let line_mng = DLineMng::at(this);
    let x = line_mng.unk_50() + MVec2::at(offset).x();
    let y = line_mng.unk_54() + MVec2::at(offset).y();
    line_mng.set_unk_5c(y);
    line_mng.set_unk_58(x);
    line_mng.set_unk_40(x);
    line_mng.set_unk_44(y);
    // `lha`, `sth`, `psq_l ..,1,3`: the halfword is widened unsigned.
    let radians = (read_f32(W106_F_67E0) * line_mng.unk_64() as f32) as f64;
    let cosine = call1_f64(W100_TRIG_COS, radians);
    line_mng.set_unk_40(line_mng.unk_40() + (step * cosine) as f32);
    let sine = call1_f64(W102_TRIG_SIN, radians);
    line_mng.set_unk_44(line_mng.unk_44() + (step * sine) as f32);
}

// ---------------------------------------------------------------------------
// 0x800C4F50
// ---------------------------------------------------------------------------

/// Turns a line object by one step and rebuilds its velocity and position.
///
/// The `+100` heading is advanced by `[+0x60] * rate`, truncated and stored
/// back. The new heading then drives four trig calls: `+0x38` becomes
/// `-speed * sin`, `+0x3C` becomes `speed * cos`, `+0x40`/`+0x44` are reloaded
/// from `+0x58`/`+0x5C` and both are moved by `step * cos` / `step * sin`.
///
/// # Original
/// - Ghidra: `FUN_800c4f50` at `0x800C4F50` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c4f50_FUN_800c4f50.c`
/// - observed: `iVar1 = (int)((float)((double)CONCAT44(0x43300000,(uint)
///   *(ushort *)(param_3 + 100)) - *(double *)(unaff_r2 + -0x67d8)) +
///   (float)((double)*(float *)(param_3 + 0x60) * param_2));`,
///   `*(short *)(param_3 + 100) = sVar6;`, the `+0x38`/`+0x3C` pair, the
///   `+0x40 = +0x58` / `+0x44 = +0x5c` reloads and the two `+0x40`/`+0x44`
///   step additions.
/// - observed: the `CONCAT44(0x43300000, x) - 2^52` chain is the unsigned
///   `u16`-to-double idiom; it is reproduced as `u16 as f64`.
///
/// # Arguments
/// - `step`: frame distance (`f1`).
/// - `rate`: turn rate applied to `+0x60` (`f2`).
/// - `this`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+100`, `+0x38`, `+0x3C`, `+0x40` and `+0x44`.
///
/// # Safety
/// `this + 0x38 .. this + 0x60` must be writable.
///
/// # Confidence
/// high - every store, constant and truncation is literal.
pub unsafe fn d_line_mng_move_on_circle_speedset(step: f64, rate: f64, this: usize) {
    let line_mng = DLineMng::at(this);
    let speed = line_mng.unk_60();
    // observed 0x800C4F8C: `fmuls f3,f3,f2` (Broadway's 25-bit frC).
    let turned = (line_mng.unk_64() as f64 as f32) + platform::fmuls(speed as f64, rate);
    let angle = turned as i32 as i16;
    line_mng.set_unk_64(angle as u16);
    // observed 0x800C4FB0..: every angle is read back through `psq_l` with
    // GQR3 (u16), so it is unsigned.
    let radians = (read_f32(W106_F_67E0) * angle as u16 as f32) as f64;
    let sine = call1_f64(W102_TRIG_SIN, radians);
    // observed 0x800C4FC0: `fneg f1,f1` then `fmuls f0,f0,f1`.
    line_mng.set_unk_38(platform::fmuls(speed as f64, -sine));
    let cosine = call1_f64(W100_TRIG_COS, radians);
    line_mng.set_unk_40(line_mng.unk_58());
    line_mng.set_unk_3c(platform::fmuls(speed as f64, cosine));
    line_mng.set_unk_44(line_mng.unk_5c());
    let cosine = call1_f64(W100_TRIG_COS, radians);
    line_mng.set_unk_40(line_mng.unk_40() + platform::fmuls(step, cosine));
    let sine = call1_f64(W102_TRIG_SIN, radians);
    line_mng.set_unk_44(line_mng.unk_44() + platform::fmuls(step, sine));
}

// ---------------------------------------------------------------------------
// 0x800C51A0
// ---------------------------------------------------------------------------

/// Advances one line state by a step, retrying through the two neighbour
/// machines and rolling back on contact.
///
/// The frame saves `+0x40`/`+0x44`/`+100`, runs [`d_line_mng_move_on_circle_speedset`], then asks
/// [`d_line_mng_check_term`] whether the move hit anything. On a hit the three words are
/// restored and `+0x38`/`+0x3C` are negated. Otherwise the heading selects a
/// retry point: below `0x4000` (and for every negative angle) the point is
/// `([+0x50] + step - half, [+0x54])` handed to [`d_line_mng_mov_frm_rightupper`] with flag `1`,
/// while `0x4000..0x7FFF` uses `([+0x50], [+0x54] - step + half)` and
/// [`d_line_mng_mov_frm_leftlower`].
///
/// # Original
/// - Ghidra: `FUN_800c51a0` at `0x800C51A0` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800c51a0_FUN_800c51a0.c`
/// - observed: the `local_24`/`local_28`/`uVar1` saves, `FUN_800c4f50();`,
///   `iVar2 = FUN_800c18b0(param_2);`, the
///   `(short)(*(short *)(param_2 + 100) + -0x4000) < 0` and
///   `-1 < (short)(*(short *)(param_2 + 100) + -0x8000)` arms, the two
///   `+0x38`/`+0x3c` stores, and the rollback that restores the three words
///   before negating `+0x38`/`+0x3c`.
/// - unknown: the `FUN_800c4f50` call prints no arguments at all; the `f1`
///   step is this function's own first argument and the `f2` turn rate is
///   exposed as `rate` because the export never sources it.
///
/// # Arguments
/// - `step`: frame distance (`f1`), forwarded to [`d_line_mng_move_on_circle_speedset`].
/// - `rate`: turn rate (`f2`), forwarded to [`d_line_mng_move_on_circle_speedset`].
/// - `this`: line object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x38`, `+0x3C`, `+0x40`, `+0x44` and `+100`, and may call one of
/// the two retry machines.
///
/// # Safety
/// `this + 0x38 .. this + 0x60` must be writable and the line query live.
///
/// # Confidence
/// medium - every branch, store and constant is literal; the `f2` turn rate is
/// the register the export drops, exposed as a parameter instead of a guessed
/// constant.
pub unsafe fn d_line_mng_move_on_circle2(step: f64, rate: f64, this: usize) {
    let line_mng = DLineMng::at(this);
    let saved_x = crate::game::layouts::RecDLineMngMoveOnCircle2This::at(this as usize).unk_40();
    let saved_y = crate::game::layouts::RecDLineMngMoveOnCircle2This::at(this as usize).unk_44();
    let saved_angle = line_mng.unk_64();
    crate::platform::in_frame(0x800C_4F50, || d_line_mng_move_on_circle_speedset(step, rate, this));
    if crate::platform::in_frame(0x800C_18B0, || d_line_mng_check_term(this)) == 0 {
        let angle = line_mng.unk_64() as i16 as i32;
        let below_quarter = ((angle - 0x4000) as i16) < 0;
        if below_quarter {
            line_mng.set_unk_3c(read_f32(W38_F_6844));
            let mut point = crate::platform::GuestLocal::new( [
                ((line_mng.unk_50() as f64 + step) as f32) - read_f32(W38_F_6818),
                line_mng.unk_54(),
            ]);
            line_mng.set_unk_38(-line_mng.unk_60());
            crate::platform::in_frame(0x800C_4B50, || d_line_mng_mov_frm_rightupper(this, point.as_mut_ptr() as usize, 1));
        } else if (angle - 0x8000) as i16 >= 0 {
            line_mng.set_unk_38(read_f32(W38_F_6844));
            let mut point = crate::platform::GuestLocal::new( [
                line_mng.unk_50(),
                ((line_mng.unk_54() as f64 - step) as f32) + read_f32(W38_F_6818),
            ]);
            line_mng.set_unk_3c(-line_mng.unk_60());
            crate::platform::in_frame(0x800C_4C50, || d_line_mng_mov_frm_leftlower(this, point.as_mut_ptr() as usize, 1));
        }
    } else {
        crate::game::layouts::RecDLineMngMoveOnCircle2This::at(this as usize).set_unk_40( saved_x);
        crate::game::layouts::RecDLineMngMoveOnCircle2This::at(this as usize).set_unk_44( saved_y);
        line_mng.set_unk_64(saved_angle);
        line_mng.set_unk_38(-line_mng.unk_38());
        line_mng.set_unk_3c(-line_mng.unk_3c());
    }
}
