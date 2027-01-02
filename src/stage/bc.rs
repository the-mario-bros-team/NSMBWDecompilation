//! `dBc_c`: 108 functions.
//!
//! Moved from `src/game/stage.rs`, `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DActor, DBaseActor, DBc, DBcStageFieldsS, DBg, DBgCtr, MVec2, MVec3, SBcLinkedS, SBcSensorS, SBcSubRecordS, SStageInfoS};
pub use from_stage::*;

/// The functions that came from `src/game/stage.rs`.
mod from_stage {
    use crate::game::layouts::{DActor, DBaseActor, DBc, DBcStageFieldsS, DBg, DBgCtr, MVec2, MVec3, SBcLinkedS, SBcSensorS, SBcSubRecordS, SStageInfoS};
    use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x80074FF0
// ---------------------------------------------------------------------------

/// Runs the attach test for one scroll-layer target and latches the layer's
/// target flags on success.
///
/// The layer's `+0xCC` kind selects the third argument of `0x8006D170`: kind
/// `6` passes `2`, kind `7` passes `4`, every other kind passes `0`. On a
/// non-zero result the layer's `+0xD4` word becomes `1` and bit `0` of the
/// `+0xD8` mask is set.
///
/// # Original
/// - Ghidra: `FUN_80074ff0` at `0x80074FF0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80074ff0_FUN_80074ff0.c`
/// - observed: `if (*(int *)(param_2 + 0xcc) == 6) uVar2 = 2;`, the same test
///   for `7` yielding `4`, then
///   `FUN_8006d170(param_1,2,uVar2,param_4,param_3,0)`, the two stores and
///   `return iVar1 != 0;`.
///
/// # Arguments
/// - `object`: first argument forwarded unchanged to `0x8006D170`.
/// - `layer`: scroll-layer object; `+0xCC` is the target kind.
/// - `param_3`/`param_4`: forwarded as the fifth/fourth argument.
///
/// # Returns
/// `1` when `0x8006D170` reports success, `0` otherwise.
///
/// # Side effects
/// Writes `layer+0xD4` and `layer+0xD8` on success.
///
/// # Safety
/// `layer+0xCC..+0xD8` must be readable/writable.
///
/// # Confidence
/// high - the kind tests, the six-argument call and both stores are literal.
pub unsafe fn d_bc_get_obj_bg_coin(object: u32, layer: usize, param_3: u32, param_4: u32) -> u32 {
    let bg_ctr = DBgCtr::at(layer);
    let mut kind = 0u32;
    if bg_ctr.mode() == 6 {
        kind = 2;
    }
    if bg_ctr.mode() == 7 {
        kind = 4;
    }
    let result = platform::call6(W33_ATTACH_TEST, object, 2, kind, param_4, param_3, 0);
    if result != 0 {
        w33_write_i32(layer + DBgCtr::OFFSET_BLOCKER, 1);
        bg_ctr.set_rev_state(bg_ctr.rev_state() | 1);
    }
    u32::from(result != 0)
}

// ---------------------------------------------------------------------------
// 0x80075070
// ---------------------------------------------------------------------------

/// Clears the five words at `+0x58..+0x68` of a scroll layer.
///
/// # Original
/// - Ghidra: `FUN_80075070` at `0x80075070` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075070_FUN_80075070.c`
/// - observed: five `*(undefined4 *)(param_1 + N) = 0;` stores for `0x58`,
///   `0x5C`, `0x60`, `0x64` and `0x68`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Zeroes five words of the layer.
///
/// # Safety
/// `layer+0x58..+0x6C` must be writable.
///
/// # Confidence
/// high - five literal stores.
pub unsafe fn d_bc_clear_bgc_save_all(layer: usize) {
    let mut offset = DBc::OFFSET_UNK_58;
    while offset <= DBc::OFFSET_UNK_68 {
        crate::game::layouts::RecDBcClearBgcSaveAllLayer::at(layer as usize).set_unk_0(offset, 0);
        offset += 4;
    }
}

// ---------------------------------------------------------------------------
// 0x800751C0
// ---------------------------------------------------------------------------

/// Claims one of the layer's two `(id, value)` slots.
///
/// The two slots are `+0x78`/`+0x7C` (values) with their ids at `+0x80`/`+0x84`.
/// An id that is already registered in either slot is rejected before the scan.
///
/// # Original
/// - Ghidra: `FUN_800751c0` at `0x800751C0` (112 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800751c0_FUN_800751c0.c`
/// - observed: the two `+0x80`/`+0x84` id comparisons returning `0`, then a
///   two-iteration loop testing `+0x78`/`+0x7C` and storing `param_3` and
///   `param_2` in the free slot.
///
/// # Arguments
/// - `layer`: scroll-layer object.
/// - `id`: slot id to register.
/// - `value`: value stored next to the id.
///
/// # Returns
/// `1` when a slot was claimed, `0` when the id already exists or both slots
/// are full.
///
/// # Side effects
/// Writes one value word and one id word.
///
/// # Safety
/// `layer+0x78..+0x88` must be readable/writable.
///
/// # Confidence
/// high - the loop bound is two and every store is literal.
pub unsafe fn d_bc_set_link_w(layer: usize, id: u32, value: u32) -> u32 {
    let bc = DBc::at(layer);
    if bc.unk_80() == id || bc.unk_84() == id {
        return 0;
    }
    let mut index = 0usize;
    while index < 2 {
        let slot = layer + index * 4;
        if crate::game::layouts::RecDBcSetLinkWSlot::at(slot as usize).unk_78() == 0 {
            crate::game::layouts::RecDBcSetLinkWSlot::at(slot as usize).set_unk_78( value);
            crate::game::layouts::RecDBcSetLinkWSlot::at(slot as usize).set_unk_80( id);
            return 1;
        }
        index += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80075230
// ---------------------------------------------------------------------------

/// Looks up the value registered for `id` in the layer's two slots.
///
/// # Original
/// - Ghidra: `FUN_80075230` at `0x80075230` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075230_FUN_80075230.c`
/// - observed: a two-iteration loop comparing `*(int *)(param_1 + i*4 + 0x80)`
///   with `param_2` and returning `*(undefined4 *)(param_1 + i*4 + 0x78)`.
///
/// # Arguments
/// - `layer`: scroll-layer object.
/// - `id`: slot id.
///
/// # Returns
/// The stored value, or `0` when the id is not registered.
///
/// # Side effects
/// None.
///
/// # Safety
/// `layer+0x78..+0x88` must be readable.
///
/// # Confidence
/// high - literal two-slot scan.
pub unsafe fn d_bc_get_link_w(layer: usize, id: u32) -> u32 {
    let mut index = 0usize;
    while index < 2 {
        if crate::game::layouts::RecDBcGetLinkWLayer::at(layer as usize).unk_80(index) == id {
            return crate::game::layouts::RecDBcGetLinkWLayer::at(layer as usize).unk_78(index);
        }
        index += 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80075270
// ---------------------------------------------------------------------------

/// Classifies the ground under a point and publishes the probe result.
///
/// Two course exceptions (`7-2` and `7-23`, read from stage info `+0x120C..+0x120E`)
/// take a shortcut: the camera owner's 80-entry float table at `+0x8FECC` is
/// indexed by `(x - scene+0x38) * scale` and compared against `y`; an index
/// beyond `0x4F` is rejected.
///
/// Every other course first reads `camera+0x8FEC4` as a height limit. When the
/// point is below that limit it runs the ground probe `0x800EB930`, walks the
/// probe's height up while it keeps returning the same code, and maps the final
/// code to a result (`3..5` → `2` with the probe triple published, `0` → `1`,
/// `1` → `3`, `2` → `4`). When the probe reports nothing, or the point is above
/// the limit, the ground scan `0x80070BA0` is consulted instead and bit `0x200`
/// decides between `1` and `0`; the "stick to the surface" loop then rounds the
/// height down to a multiple of `0x10`.
///
/// # Original
/// - Ghidra: `FUN_80075270` at `0x80075270` (752 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075270_FUN_80075270.c`
/// - observed: `*(undefined4 *)(r13 - 0x58d4) = 0;`, the `+0x120c`/`+0x120d`/
///   `+0x120e` course tests, the `0x4f` bound on the table index, the two
///   `FUN_800eb930` calls, the `iVar6 - 3U < 3` / `iVar6 == 0/1/2` mapping, the
///   `FUN_80070ba0` fallback with bit `0x200`, and the final
///   `CONCAT44(0x43300000, ...) - *(double *)(r2 - 0x7438)` that yields
///   `-(height & 0xFFF0)` as a float.
///
/// # Arguments
/// - `x`: world x of the point.
/// - `y`: world height of the point; the probe loop overwrites it.
/// - `param_3`: forwarded to both probe/scan callees.
/// - `out`: optional address that receives the probed height (or the height
///   limit when the shortcut path is taken); `0` skips the write.
///
/// # Returns
/// `0` (nothing), `1` (surface found), `2` (probe triple published), `3`
/// (shortcut surface) or `4` (probe code `2`).
///
/// # Side effects
/// Clears/sets [`W33_G_PROBE_STATE`] and may write [`W33_G_PROBE_X`],
/// [`W33_G_PROBE_Z`], [`W33_G_PROBE_LAYER`]; writes `*out`.
///
/// # Safety
/// The stage-info, scene, camera and probe owner globals must be live; `out`
/// must be null or writable.
///
/// # Confidence
/// medium - every branch is literal, but the probe codes' meanings and the
/// role of the `+0x8FECC` table are inferred from the surrounding stage code.
pub unsafe fn d_bc_check_water(x: f64, mut y: f64, param_3: u32, out: usize) -> u8 {
    write_u32(W33_G_PROBE_STATE, 0);
    let info = read_u32(G_STAGE_INFO) as usize;
    let course = SStageInfoS::at(info).stage_id();
    let area = SStageInfoS::at(info).area_id();
    let shortcut = (course == 7 && area == 2)
        || (course == 7 && area == 0x17 && SStageInfoS::at(info).stage_index() == 3);
    if shortcut {
        if out == 0 {
            return 0;
        }
        let scene = read_u32(G_BG_SCENE) as usize;
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        // `fctiwz` + `lwz` then `cmpli`: signed conversion, unsigned compare.
        let index = ((x as f32 - DBg::at(scene).unk_38()) * read_f32(W33_F_CELL_INV)) as i32 as u32;
        if index > 0x4f {
            return 0;
        }
        let height = crate::game::layouts::RecDBcCheckWaterCamera::at(camera as usize).no_limit_rows(index as usize);
        write_f32(out, height);
        if (height as f64) < y {
            return 0;
        }
        return 3;
    }
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let limit = DBg::at(camera).unk_8fec4();
    if (limit as f64) < y {
        let mut point = crate::platform::GuestLocal::new( [x as f32, y as f32]);
        let mut hit = crate::platform::GuestLocal::new( [0u32;
 2]);
        let mut height = crate::platform::GuestLocal::new( [0f32;
 1]);
        let mut layer = crate::platform::GuestLocal::new( [0u16;
 1]);
        let owner = read_u32(W33_G_PROBE_OWNER);
        let mut code = platform::call6(
            W33_GROUND_PROBE,
            owner,
            point.as_mut_ptr() as u32,
            hit.as_mut_ptr() as u32,
            height.as_mut_ptr() as u32,
            layer.as_mut_ptr() as u32,
            param_3,
        ) as u8 as i8 as i32;
        if code != -1 {
            let step = read_f32(W33_F_PROBE_STEP);
            let mut next = step + height[0];
            loop {
                point[1] = next;
                let repeat = platform::call6(
                    W33_GROUND_PROBE,
                    owner,
                    point.as_mut_ptr() as u32,
                    0,
                    height.as_mut_ptr() as u32,
                    0,
                    param_3,
                ) as u8 as i8 as i32;
                if code != repeat {
                    break;
                }
                next = step + height[0];
            }
            if out != 0 {
                write_f32(out, height[0]);
            }
            if (code as u32).wrapping_sub(3) < 3 {
                write_u32(W33_G_PROBE_X, hit[0]);
                write_u32(W33_G_PROBE_Z, hit[1]);
                write_u16(W33_G_PROBE_LAYER, layer[0]);
                write_u32(W33_G_PROBE_STATE, 2);
                return 2;
            }
            if code == 0 {
                return 1;
            }
            if code == 1 {
                return 3;
            }
            if code == 2 {
                return 4;
            }
        }
        let flags = w33_call2_f64_u32_arg(W33_GROUND_SCAN, x, y, param_3);
        if (flags & 0x200) == 0 {
            return 0;
        }
        if out != 0 {
            let step = read_f32(W33_F_PROBE_STEP_BACK) as f64;
            let floor = read_f32(W33_F_PROBE_FLOOR) as f64;
            loop {
                if floor <= y {
                    break;
                }
                y = (y as f32 + step as f32) as f64;
                let again = w33_call2_f64_u32_arg(W33_GROUND_SCAN, x, y, param_3);
                if (again & 0x200) == 0 {
                    break;
                }
            }
            let masked = ((y as f32 - step as f32) as i32 as u32) & 0xfff0;
            // observed: the CONCAT44/0x80000000 pair below is the signed
            // int → f64 conversion, so the stored value is `-(masked)`.
            write_f32(out, 0u32.wrapping_sub(masked) as i32 as f32);
        }
        return 1;
    }
    if out != 0 {
        write_f32(out, limit);
    }
    DBg::at(camera).unk_9002c()
}

// ---------------------------------------------------------------------------
// 0x80075750
// ---------------------------------------------------------------------------

/// Copies the last accepted ground-probe result into a caller's pair.
///
/// # Original
/// - Ghidra: `FUN_80075750` at `0x80075750` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075750_FUN_80075750.c`
/// - observed: `if (*(int *)(unaff_r13 + -0x58d4) == 2)` then two word copies
///   from `r13-0x58d0` / `r13-0x58cc` and `return 1;`.
///
/// # Arguments
/// - `out`: two writable words.
///
/// # Returns
/// `1` when a probe result is stored, `0` otherwise.
///
/// # Side effects
/// Writes `out[0]` and `out[1]` only when the state word is `2`.
///
/// # Safety
/// `out` must be writable for eight bytes.
///
/// # Confidence
/// high - a state test and two literal copies.
pub unsafe fn d_bc_get_air_water_hit_pos(out: usize) -> u32 {
    if read_u32(W33_G_PROBE_STATE) == 2 {
        write_u32(out, read_u32(W33_G_PROBE_X));
        crate::game::layouts::RecDBcGetAirWaterHitPosOut::at(out as usize).set_unk_4( read_u32(W33_G_PROBE_Z));
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80075780
// ---------------------------------------------------------------------------

/// Copies the `u16` layer word of the last ground probe.
///
/// # Original
/// - Ghidra: `FUN_80075780` at `0x80075780` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075780_FUN_80075780.c`
/// - observed: the same `r13-0x58d4 == 2` gate, then
///   `*param_1 = *(undefined2 *)(unaff_r13 + -0x58c8);`.
///
/// # Arguments
/// - `out`: one writable `u16`.
///
/// # Returns
/// `1` when a value is stored, `0` otherwise.
///
/// # Side effects
/// Writes `out[0]`.
///
/// # Safety
/// `out` must be writable for two bytes.
///
/// # Confidence
/// high - literal halfword copy behind one test.
pub unsafe fn d_bc_get_air_water_hit_angle(out: usize) -> u32 {
    if read_u32(W33_G_PROBE_STATE) == 2 {
        write_u16(out, read_u16(W33_G_PROBE_LAYER));
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800757B0
// ---------------------------------------------------------------------------

/// Looks downwards for the ground under a point (four small entries that share one
/// body at `0x80075820`; this is the first).
///
/// # Original
/// - Ghidra: `FUN_800757b0` at `0x800757B0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800757b0_FUN_800757b0.c`
/// - observed: `FUN_80075820(param_1,param_2,0,param_3,param_4,(int)param_5,0,0);`
///
/// # Arguments
/// - `param_1`..`param_2`: forwarded to `0x80075820`.
/// - `param_3`/`param_4`: forwarded as its fourth/fifth argument.
/// - `mode`: forwarded as the sixth argument (sign-extended byte).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80075820` does.
///
/// # Safety
/// The arguments must satisfy `0x80075820`.
///
/// # Confidence
/// high - one forwarding call, every argument visible.
pub unsafe fn d_bc_check_ground(a1: u32, a2: u32, a3: u32, a4: u32, mode: u8) -> u32 {
    w33_call8(0x8007_5820, a1, a2, 0, a3, a4, mode as i8 as i32 as u32, 0, 0)
}

// ---------------------------------------------------------------------------
// 0x800757E0
// ---------------------------------------------------------------------------

/// Creates one scroll layer with a separate third argument and mode byte.
///
/// # Original
/// - Ghidra: `FUN_800757e0` at `0x800757E0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800757e0_FUN_800757e0.c`
/// - observed:
///   `FUN_80075820(param_1,param_2,0,param_4,param_5,(int)param_6,param_3,0);`
///
/// # Arguments
/// - `param_1`/`param_2`: forwarded.
/// - `param_3`: forwarded as the seventh argument (the `0x80075820` "extra"
///   pointer).
/// - `param_4`/`param_5`: forwarded as the fourth/fifth argument.
/// - `mode`: forwarded as the sixth argument.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80075820` does.
///
/// # Safety
/// The arguments must satisfy `0x80075820`.
///
/// # Confidence
/// high - one forwarding call with the shuffled argument order visible.
pub unsafe fn d_bc_check_ground_57e0(a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, mode: u8) -> u32 {
    w33_call8(
        0x8007_5820,
        a1,
        a2,
        0,
        a4,
        a5,
        mode as i8 as i32 as u32,
        a3,
        0,
    )
}

// ---------------------------------------------------------------------------
// 0x80075800
// ---------------------------------------------------------------------------

/// Creates one scroll layer in the default "no mode" configuration.
///
/// # Original
/// - Ghidra: `FUN_80075800` at `0x80075800` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075800_FUN_80075800.c`
/// - observed:
///   `FUN_80075820(param_1,param_2,0,param_3,param_4,0xffffffff,0,1);`
///
/// # Arguments
/// - `param_1`..`param_4`: forwarded to `0x80075820` with `0` in the third
///   slot, mode `-1` and the trailing flag `1`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80075820` does.
///
/// # Safety
/// The arguments must satisfy `0x80075820`.
///
/// # Confidence
/// high - the constant arguments are all visible.
pub unsafe fn d_bc_check_ground_half(a1: u32, a2: u32, a3: u32, a4: u32) -> u32 {
    w33_call8(0x8007_5820, a1, a2, 0, a3, a4, 0xffff_ffff, 0, 1)
}

// ---------------------------------------------------------------------------
// 0x80076630
// ---------------------------------------------------------------------------

/// Is a point inside a solid object (lift, block)? Kinds `5` to `9` are left out.
///
/// A layer qualifies when the mask intersects its `+0xDD` byte, its `+0xDE`
/// group byte matches `group`, its `+0xD4` word is `0` and its `+0xCC` kind is
/// outside `5..=9`; the point test itself is
/// [`bg_unit_contains_point`] with the `r2-0x7440` zero as the world base.
///
/// # Original
/// - Ghidra: `FUN_80076630` at `0x80076630` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80076630_FUN_80076630.c`
/// - observed: the `+0xdd`/`+0xde`/`+0xd4` tests, the
///   `4 < *(int *)(iVar2 + 0xcc) - 5U` bound and the
///   `FUN_80080670((double)*(float *)(r2 - 0x7440),iVar2,&local_28)` call; the
///   walk advances through `+0x04`.
///
/// # Arguments
/// - `x`: point x (the export's first `double`, converted to `f32`).
/// - `y`: point y (the export's second `double`).
/// - `mask`: layer mask byte.
/// - `group`: layer group byte.
///
/// # Returns
/// `1` when a qualifying layer contains the point, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Every layer in the list must be readable through `+0xDE`.
///
/// # Confidence
/// medium - the filters are literal; the `mask`/`group` roles are inferred from
/// the fields stored by [`d_bg_ctr_set_common`].
pub unsafe fn d_bc_check_obj_bg(x: f64, y: f64, mask: u8, group: u32) -> u32 {
    let mut point = crate::platform::GuestLocal::new( [x as f32, y as f32, read_f32(W33_F_PROBE_FLOOR)]);
    let mut layer = read_u32(W33_G_SCROLL_HEAD) as usize;
    while layer != 0 {
        if (mask & DBgCtr::at(layer).unk_dd()) != 0
            && group == DBgCtr::at(layer).unk_de() as u32
            && crate::game::layouts::RecDBcCheckObjBgLayer::at(layer as usize).blocker() == 0
            && (DBgCtr::at(layer).mode() as u32).wrapping_sub(5) > 4
            && bg_unit_contains_point(
                read_f32(W33_F_PROBE_FLOOR) as f64,
                layer,
                point.as_ptr() as usize,
            ) != 0
        {
            return 1;
        }
        layer = DBgCtr::at(layer).next() as usize;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800767F0
// ---------------------------------------------------------------------------

/// Is there a wire net at a point, either as a tile or as a solid object of kind
/// `8`?
///
/// When the ground scan reports bit `0x400` and a depth of at least `2`, the
/// answer is `1` without touching the layer list. Otherwise the list is walked
/// for a layer whose `+0xDE` group matches, whose `+0xD4` word is `0`, whose
/// `+0xCC` kind is exactly `8`, whose `+0x00` word is non-zero and which
/// contains the point (again through [`bg_unit_contains_point`]).
///
/// # Original
/// - Ghidra: `FUN_800767f0` at `0x800767F0` (224 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800767f0_FUN_800767f0.c`
/// - observed: `FUN_80070ba0` / `FUN_80070bf0` with the two converted floats,
///   the `(uVar1 & 0x400) == 0 || uVar2 < 2` test, the
///   `param_3 == *(byte *)(piVar5 + 0xde)` / `piVar5[0x35] == 0` /
///   `piVar5[0x33] == 8` / `*piVar5 != 0` tests and the `FUN_80080670` call.
///
/// # Arguments
/// - `x`: point x (the export's first `double`).
/// - `y`: point y (the export's second `double`).
/// - `group`: layer group byte.
///
/// # Returns
/// `1` when the scan shortcut applies or a qualifying layer contains the point,
/// `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Every layer in the list must be readable through `+0xDF`.
///
/// # Confidence
/// medium - the branch structure and filters are literal; the meaning of the
/// scan's `0x400` bit is inferred.
pub unsafe fn d_bc_check_wire_net(x: f64, y: f64, group: u32) -> u32 {
    let mut point = crate::platform::GuestLocal::new( [x as f32, y as f32, read_f32(W33_F_PROBE_FLOOR)]);
    let flags = w33_call2_f64_u32_arg(W33_GROUND_SCAN, point[0] as f64, point[1] as f64, group);
    let depth = w33_call2_f64_u32_arg(
        W33_GROUND_SCAN_DEPTH,
        point[0] as f64,
        point[1] as f64,
        group,
    );
    if (flags & 0x400) == 0 || depth < 2 {
        let mut layer = read_u32(W33_G_SCROLL_HEAD) as usize;
        while layer != 0 {
            if group == DBgCtr::at(layer).unk_de() as u32
                && crate::game::layouts::RecDBcCheckWireNetLayer::at(layer as usize).blocker() == 0
                && DBgCtr::at(layer).mode() == 8
                && bg_unit_contains_point(
                    read_f32(W33_F_PROBE_FLOOR) as f64,
                    layer,
                    point.as_ptr() as usize,
                ) != 0
                && DBgCtr::at(layer).owner() != 0
            {
                return 1;
            }
            layer = DBgCtr::at(layer).next() as usize;
        }
        return 0;
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800704D0
// ---------------------------------------------------------------------------

/// Quantizes a world position to a 16-pixel map cell and reports a change.
///
/// The cached cell is `(x, -y)` truncated to integers and rounded down to a
/// multiple of `0x10`. If both halves already match the cache nothing is
/// written and the function returns `0`; otherwise the cache is replaced and
/// it returns `1`.
///
/// # Original
/// - Ghidra: `FUN_800704d0` at `0x800704D0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800704d0_FUN_800704d0.c`
/// - observed: `(uint)*(ushort *)(unaff_r13 + -0x58d8) == ((int)param_1 & 0xfff0U)`
///   and the matching `-param_2` test, followed by the two halfword stores and
///   `uVar1 = 1;`.
///
/// # Arguments
/// - `x`: world x coordinate.
/// - `y`: world y (depth) coordinate; the cache stores its negation.
///
/// # Returns
/// `1` when the quantized cell changed, `0` when it was already cached.
///
/// # Side effects
/// Rewrites the two small-data halfwords at `r13-0x58D8`/`r13-0x58D6`.
///
/// # Safety
/// Both small-data slots must be writable.
///
/// # Confidence
/// high - both comparisons, both stores and the two return values are literal.
pub unsafe fn d_bc_is_different_pos(x: f64, y: f64) -> u32 {
    let cell_x = ((x as i32 as u32) & 0xfff0) as u16;
    let cell_y = (((-y) as i32 as u32) & 0xfff0) as u16;
    if read_u16(W61_CELL_CACHE_X) == cell_x && read_u16(W61_CELL_CACHE_Y) == cell_y {
        0
    } else {
        write_u16(W61_CELL_CACHE_X, cell_x);
        write_u16(W61_CELL_CACHE_Y, cell_y);
        1
    }
}

// ---------------------------------------------------------------------------
// 0x80070600
// ---------------------------------------------------------------------------

/// Stores a candidate tag and its shifted word, reporting whether it is `3`.
///
/// # Original
/// - Ghidra: `FUN_80070600` at `0x80070600` (36 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070600_FUN_80070600.c`
/// - observed: `*(byte *)(param_1 + 0xa4) = param_2;`
///   `*(uint *)(param_1 + 0xa0) = (uint)param_2 << 0x10;` and
///   `return (3 - param_2 | param_2 - 3) >> 0x1f;`.
///
/// # Arguments
/// - `this`: entry object.
/// - `tag`: candidate tag byte.
///
/// # Returns
/// `1` when `tag != 3`, `0` when the tag is exactly `3`.
///
/// # Side effects
/// Writes the tag at `+0xA4` and `tag << 16` at `+0xA0`.
///
/// # Safety
/// `this+0xA0..+0xA5` must be writable.
///
/// # Confidence
/// high - the two stores are literal and the mask expression reduces to
/// `tag != 3` for the byte input.
pub unsafe fn d_bc_set_foot_attr(this: usize, tag: u8) -> u32 {
    crate::game::layouts::DBc::at(this as usize).set_unk_a4(tag);
    crate::game::layouts::DBc::at(this as usize).set_unk_a0((tag as u32) << 16);
    u32::from(tag != 3)
}

// ---------------------------------------------------------------------------
// 0x80070630
// ---------------------------------------------------------------------------

/// Clears kind `7` from bits 16..23 of a candidate and forwards it.
///
/// # Original
/// - Ghidra: `FUN_80070630` at `0x80070630` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070630_FUN_80070630.c`
/// - observed: `if ((param_2 >> 0x10 & 0xff) == 7) param_2 = param_2 & 0xff00ffff;`
///   then `FUN_80070650(param_1,param_2);`.
///
/// # Arguments
/// - `this`: entry object.
/// - `candidate`: packed tag/candidate word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever [`d_bc_check_foot_attr`] does with the masked candidate.
///
/// # Safety
/// `this` must be a valid entry object; the callee touches `+0xA0..+0xA5`.
///
/// # Confidence
/// high - the mask test and the forward call are literal.
pub unsafe fn d_bc_check_foot_attr2(this: usize, candidate: u32) -> u32 {
    let mut value = candidate;
    if (value >> 16) & 0xff == 7 {
        value &= 0xff00_ffff;
    }
    platform::call2(W61_CALL_80070650, this as u32, value)
}

// ---------------------------------------------------------------------------
// 0x80070650
// ---------------------------------------------------------------------------

/// Keeps the heavier candidate in the object's `+0xA0`/`+0xA4` slot.
///
/// The candidate tag indexes [`W61_WEIGHT_TABLE`]. The slot is updated only
/// when the new tag's weight is greater than the current tag's weight. The
/// return value reports whether the stored tag is still `3`.
///
/// # Original
/// - Ghidra: `FUN_80070650` at `0x80070650` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070650_FUN_80070650.c`
/// - observed: `if (*(int *)(&DAT_802ef598 + (param_2 >> 0xe & 0x3fc)) <
///   *(int *)(&DAT_802ef598 + (uint)*(byte *)(param_1 + 0xa4) * 4))`, then the
///   `+0xA4`/`+0xA0` stores, then `if (*(char *)(param_1 + 0xa4) == '\x03')`.
///
/// # Arguments
/// - `this`: entry object.
/// - `candidate`: packed tag/candidate word.
///
/// # Returns
/// `0` when the currently stored tag is `3`, otherwise `1`.
///
/// # Side effects
/// May rewrite the tag byte at `+0xA4` and the word at `+0xA0`.
///
/// # Safety
/// `this+0xA0..+0xA5` must be readable/writable.
///
/// # Confidence
/// medium - the stores and comparisons are literal; the table's role as a
/// weight ranking is inferred from the three sibling functions.
pub unsafe fn d_bc_check_foot_attr(this: usize, candidate: u32) -> u32 {
    let new_weight = crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0(((candidate >> 14) & 0x3fc) as usize);
    let current_weight = crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0_i32((crate::game::layouts::DBc::at(this as usize).unk_a4() as usize));
    // observed 0x80070670: `cmp r5,r0` / `ble` past the store, so it stores when the
    // current entry's table value is the greater (a smaller value ranks higher).
    if current_weight > new_weight {
        crate::game::layouts::DBc::at(this as usize).set_unk_a4((candidate >> 16) as u8);
        crate::game::layouts::DBc::at(this as usize).set_unk_a0(candidate);
    }
    if crate::game::layouts::DBc::at(this as usize).unk_a4() == 3 {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x800706A0
// ---------------------------------------------------------------------------

/// Keeps the lighter candidate in the object's `+0xA8`/`+0xAC` slot.
///
/// This is the mirror of [`d_bc_check_foot_attr`]: it stores only when the current
/// tag's weight is greater than the candidate's weight.
///
/// # Original
/// - Ghidra: `FUN_800706a0` at `0x800706A0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800706a0_FUN_800706a0.c`
/// - observed: `if (*(int *)(&DAT_802ef598 + current * 4) <=
///   *(int *)(&DAT_802ef598 + (param_2 >> 0xe & 0x3fc))) return;` then the
///   `+0xAC`/`+0xA8` stores.
///
/// # Arguments
/// - `this`: entry object.
/// - `candidate`: packed tag/candidate word.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May rewrite the tag byte at `+0xAC` and the word at `+0xA8`.
///
/// # Safety
/// `this+0xA8..+0xAD` must be readable/writable.
///
/// # Confidence
/// medium - the comparison and stores are literal; the ranking role is
/// inferred from the shared table and the sibling functions.
pub unsafe fn d_bc_check_head_attr(this: usize, candidate: u32) {
    let new_weight = crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0(((candidate >> 14) & 0x3fc) as usize);
    let current_weight = crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0_i32((crate::game::layouts::DBc::at(this as usize).unk_ac() as usize));
    if current_weight <= new_weight {
        return;
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_ac((candidate >> 16) as u8);
    crate::game::layouts::DBc::at(this as usize).set_unk_a8(candidate);
}

// ---------------------------------------------------------------------------
// 0x800706E0
// ---------------------------------------------------------------------------

/// Keeps the lighter candidate in one of the indexed slots at `+0xB0`/`+0xB8`.
///
/// `slot` is the entry index: the tag byte is at `+0xB8 + slot` and the word
/// at `+0xB0 + slot * 4`.
///
/// # Original
/// - Ghidra: `FUN_800706e0` at `0x800706E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800706e0_FUN_800706e0.c`
/// - observed: the current tag read `*(byte *)(param_1 + param_3 + 0xb8)`, the
///   table comparison, then the `+0xB8` byte store and the
///   `+0xB0 + param_3 * 4` word store.
///
/// # Arguments
/// - `this`: entry object.
/// - `candidate`: packed tag/candidate word.
/// - `slot`: index of the indexed slot pair.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May rewrite one tag byte and one word in the `+0xB0` array.
///
/// # Safety
/// `this+0xB0+slot*4` and `this+0xB8+slot` must be readable/writable.
///
/// # Confidence
/// medium - the addressing and comparison are literal; the ranking role is
/// inferred from [`d_bc_check_foot_attr`] and [`d_bc_check_head_attr`].
pub unsafe fn d_bc_check_wall_attr(this: usize, candidate: u32, slot: usize) {
    let new_weight = crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0(((candidate >> 14) & 0x3fc) as usize);
    let current_weight =
        crate::game::layouts::GlbW61WeightTableAt802ef598::at(W61_WEIGHT_TABLE as usize).unk_0_i32((crate::game::layouts::RecDBcCheckWallAttrThis::at(this as usize).unk_b8(slot) as usize));
    if current_weight <= new_weight {
        return;
    }
    crate::game::layouts::RecDBcCheckWallAttrThis::at(this as usize).set_unk_b8(slot, (candidate >> 16) as u8);
    crate::game::layouts::RecDBcCheckWallAttrThis::at(this as usize).set_unk_b0(slot, candidate);
}

// ---------------------------------------------------------------------------
// 0x80070740
// ---------------------------------------------------------------------------

/// Reads the tag byte of one indexed slot at `+0xB0`/`+0xB8`.
///
/// # Original
/// - Ghidra: `FUN_80070740` at `0x80070740` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070740_FUN_80070740.c`
/// - observed: `return *(uint *)(param_1 + param_2 * 4 + 0xb0) >> 0x10 & 0xff;`.
///
/// # Arguments
/// - `this`: entry object.
/// - `slot`: index of the indexed slot pair.
///
/// # Returns
/// The tag byte in bits 16..23 of the slot word.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xB0+slot*4` must be readable.
///
/// # Confidence
/// high - a single shift and mask.
pub unsafe fn d_bc_get_wall_attr(this: usize, slot: usize) -> u32 {
    (crate::game::layouts::RecDBcGetWallAttrThis::at(this as usize).unk_b0(slot) >> 16) & 0xff
}

// ---------------------------------------------------------------------------
// 0x80070760
// ---------------------------------------------------------------------------

/// Classifies the object's signed height into one of six bands.
///
/// The raw height comes from [`d_bc_get_saka_angle`] with `0` (do not invert), is
/// passed through the `0x802DE514` reducer, and is then compared with the
/// thresholds `0x4FD`, `0xE72`, `0x1975` and `0x268B`. The last band uses the
/// original sign of the reduced value, so negative heights fall past `4`.
///
/// # Original
/// - Ghidra: `FUN_80070760` at `0x80070760` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070760_FUN_80070760.c`
/// - observed: the four `if` tests and
///   `4 - ((uint)(uVar3 < 0x268b) - ((int)uVar3 >> 0x1f))`.
///
/// # Arguments
/// - `this`: entry object.
///
/// # Returns
/// Band index `0`..`5` (5 only for a negative reduced height).
///
/// # Side effects
/// None; [`d_bc_get_saka_angle`] only reads.
///
/// # Safety
/// `this` must be a readable entry object with the fields used by
/// [`d_bc_get_saka_angle`].
///
/// # Confidence
/// medium - the comparisons are literal; the `0x802DE514` reduction is called
/// by address because its body is outside this lane.
pub unsafe fn d_bc_get_saka_type(this: usize) -> u32 {
    let raw = platform::call2(W61_CALL_800708C0, this as u32, 0) as u16 as i16 as i32;
    let value = platform::call1(W61_CALL_802DE514, raw as u32) as u16 as i16 as i32;
    if value < 0x4fd {
        0
    } else if value < 0xe72 {
        1
    } else if value < 0x1975 {
        2
    } else {
        let below = u32::from((value as u32) < 0x268b);
        let negative = (value >> 31) as u32 & 1;
        // observed 0x800707C0 `subfe r3,r0,r3` + 0x800707C4 `addi r3,r3,4`: the
        // sign term is subtracted (the arm is unreachable for negative values,
        // because the `value < 0x4FD` arm already took them).
        4 - below - negative
    }
}

// ---------------------------------------------------------------------------
// 0x800707E0
// ---------------------------------------------------------------------------

/// Reports whether the object's signed height is positive.
///
/// # Original
/// - Ghidra: `FUN_800707e0` at `0x800707E0` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800707e0_FUN_800707e0.c`
/// - observed: `sVar1 = FUN_800708c0(param_1,0);` then
///   `return (uint)(-(int)sVar1 & ~(int)sVar1) >> 0x1f;`.
///
/// # Arguments
/// - `this`: entry object.
///
/// # Returns
/// `1` when the height is greater than zero, `0` when it is zero or negative.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same field requirements as [`d_bc_get_saka_angle`].
///
/// # Confidence
/// high - the sign test is literal and only the callee's height role is
/// inferred.
pub unsafe fn d_bc_get_saka_dir(this: usize) -> u32 {
    let value = platform::call2(W61_CALL_800708C0, this as u32, 0) as u16 as i16 as i32;
    // 0x80070800: rlwinm r3,r0,1,31,31 is a logical shift (0 or 1), not an
    // arithmetic one.
    ((-value & !value) as u32) >> 31
}

// ---------------------------------------------------------------------------
// 0x80070820
// ---------------------------------------------------------------------------

/// Positive-height test with an optional inversion for one direction.
///
/// # Original
/// - Ghidra: `FUN_80070820` at `0x80070820` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070820_FUN_80070820.c`
/// - observed: `uVar1 = FUN_800707e0(); uVar1 = (-uVar1 | uVar1) >> 0x1f;`
///   then `if (param_2 == 1) uVar1 = uVar1 ^ 1;`.
///
/// # Arguments
/// - `this`: entry object.
/// - `direction`: when `1`, the result is inverted.
///
/// # Returns
/// `1`/`0` as produced by the positive-height test, inverted for `direction == 1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same field requirements as [`d_bc_get_saka_dir`].
///
/// # Confidence
/// high - the normalisation and the conditional xor are literal.
pub unsafe fn d_bc_get_saka_up_down(this: usize, direction: u32) -> u32 {
    let positive = platform::call2(W61_CALL_800707E0, this as u32, 0);
    let flag = (positive.wrapping_neg() | positive) >> 31;
    if direction == 1 {
        flag ^ 1
    } else {
        flag
    }
}

// ---------------------------------------------------------------------------
// 0x80070870
// ---------------------------------------------------------------------------

/// Classifies one signed entry of the direction table.
///
/// # Original
/// - Ghidra: `FUN_80070870` at `0x80070870` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070870_FUN_80070870.c`
/// - observed: `sVar1 = *(short *)(&DAT_802ef548 + param_3 * 2);`, the zero
///   early return `2`, the optional negation for `param_2 == 1`, and
///   `if (0 < sVar1) return 1; return 0;`.
///
/// # Arguments
/// - `_this`: unused first argument.
/// - `direction`: when `1`, the table entry is negated.
/// - `index`: direction-table index.
///
/// # Returns
/// `2` for a zero entry, `1` for a positive entry, `0` for a negative entry.
///
/// # Side effects
/// None.
///
/// # Safety
/// `W61_DIRECTION_TABLE + index*2` must be readable.
///
/// # Confidence
/// high - every branch and the single table load are literal.
pub unsafe fn d_bc_get_saka_up_down_0870(_this: u32, direction: u32, index: usize) -> u32 {
    let mut value = crate::game::layouts::GlbW61DirectionTableAt802ef548::at(W61_DIRECTION_TABLE as usize).unk_0(index) as i16 as i32;
    if value == 0 {
        return 2;
    }
    if direction == 1 {
        value = -value;
    }
    u32::from(value > 0)
}

// ---------------------------------------------------------------------------
// 0x800708C0
// ---------------------------------------------------------------------------

/// Reads the object's signed height, optionally negated.
///
/// When bit `0x8000` of `+0x88` is clear the height is the halfword at
/// `+0xBE`. When the bit is set the height comes from the object at `+0x50`,
/// halfword `+0x2C`, unless that pointer is null (leaving zero).
///
/// # Original
/// - Ghidra: `FUN_800708c0` at `0x800708C0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800708c0_FUN_800708c0.c`
/// - observed: `if ((*(uint *)(param_1 + 0x88) & 0x8000) == 0)` reading
///   `+0xBE`, `else if (*(int *)(param_1 + 0x50) != 0)` reading
///   `*(short *)(...+0x2c)`, then the `param_2 == 1` short negation.
///
/// # Arguments
/// - `this`: entry object.
/// - `invert`: when `1`, returns the negated height.
///
/// # Returns
/// Signed height in the range of an `i16`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x50..+0x54`, `this+0x88..+0x8C` and one of `this+0xBE` or
/// `[this+0x50]+0x2C` must be readable.
///
/// # Confidence
/// medium - the loads and negation are literal; the `0x8000` bit and the
/// `+0x50` object are inferred to describe an attached path/floor record.
pub unsafe fn d_bc_get_saka_angle(this: usize, invert: u32) -> i32 {
    let mut value = 0i32;
    if crate::game::layouts::DBc::at(this as usize).unk_88() & 0x8000 == 0 {
        value = crate::game::layouts::DBc::at(this as usize).unk_be() as i16 as i32;
    } else if crate::game::layouts::DBc::at(this as usize).unk_50() != 0 {
        value = SBcLinkedS::at(crate::game::layouts::DBc::at(this as usize).unk_50() as usize).unk_2c() as i32;
    }
    if invert == 1 {
        value = (value as i16).wrapping_neg() as i32;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80070900
// ---------------------------------------------------------------------------

/// Selects the height sign from the floor threshold at `r2-0x7440`.
///
/// When the threshold is at or below the probe value the non-inverted height
/// is requested; otherwise the inverted height is requested.
///
/// # Original
/// - Ghidra: `FUN_80070900` at `0x80070900` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070900_FUN_80070900.c`
/// - observed: `if ((double)*(float *)(unaff_r2 + -0x7440) <= param_1)` calling
///   `FUN_800708c0(param_2,0)`, else `FUN_800708c0(param_2,1)`.
///
/// # Arguments
/// - `threshold`: probe value compared against the shared floor.
/// - `this`: entry object forwarded to [`d_bc_get_saka_angle`].
///
/// # Returns
/// The callee's `r3`, forwarded unchanged.
///
/// # Side effects
/// None beyond the read-only callee.
///
/// # Safety
/// `this` must satisfy the requirements of [`d_bc_get_saka_angle`].
///
/// # Confidence
/// medium - the branch is literal; both arms are tail branches
/// (`0x80070914`/`0x8007091C b 0x800708C0`), so the callee result is returned.
pub unsafe fn d_bc_get_saka_angle_by_speed(threshold: f64, this: u32) -> u32 {
    if read_f32(W33_F_PROBE_FLOOR) as f64 <= threshold {
        platform::call2(W61_CALL_800708C0, this, 0)
    } else {
        platform::call2(W61_CALL_800708C0, this, 1)
    }
}

// ---------------------------------------------------------------------------
// 0x80070920
// ---------------------------------------------------------------------------

/// Height with the half-turn offset `-0x8000` applied when requested.
///
/// # Original
/// - Ghidra: `FUN_80070920` at `0x80070920` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070920_FUN_80070920.c`
/// - observed: `iVar1 = FUN_800708c0(param_1,0);` then
///   `iVar1 = (int)(short)((short)iVar1 + -0x8000);`.
///
/// # Arguments
/// - `this`: entry object.
/// - `half_turn`: when `1`, adds `-0x8000` in 16-bit arithmetic.
///
/// # Returns
/// The height, optionally with the half-turn offset.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same field requirements as [`d_bc_get_saka_angle`].
///
/// # Confidence
/// high - the call and the 16-bit addition are literal.
pub unsafe fn d_bc_get_saka_move_angle(this: u32, half_turn: u32) -> i32 {
    let mut value = platform::call2(W61_CALL_800708C0, this, 0) as u16 as i16 as i32;
    if half_turn == 1 {
        value = (value as i16).wrapping_add(i16::MIN) as i32;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80070960
// ---------------------------------------------------------------------------

/// Reads the second signed height at `+0xC2`.
///
/// # Original
/// - Ghidra: `FUN_80070960` at `0x80070960` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070960_FUN_80070960.c`
/// - observed: `if (param_2 != 1) return (int)*(short *)(param_1 + 0xc2);`
///   and `return (int)-*(short *)(param_1 + 0xc2);`.
///
/// # Arguments
/// - `this`: entry object.
/// - `invert`: when `1`, returns the negated value.
///
/// # Returns
/// The halfword at `+0xC2` as a signed integer.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xC2..+0xC4` must be readable.
///
/// # Confidence
/// high - a single halfword load and a branch.
pub unsafe fn d_bc_get_head_saka_angle(this: usize, invert: u32) -> i32 {
    let value = crate::game::layouts::DBc::at(this as usize).unk_c2() as i16 as i32;
    if invert == 1 {
        -value
    } else {
        value
    }
}

// ---------------------------------------------------------------------------
// 0x80070980
// ---------------------------------------------------------------------------

/// Second height with the half-turn offset `-0x8000` applied when requested.
///
/// # Original
/// - Ghidra: `FUN_80070980` at `0x80070980` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070980_FUN_80070980.c`
/// - observed: `iVar1 = FUN_80070960(param_1,0);` then
///   `iVar1 = (int)(short)((short)iVar1 + -0x8000);`.
///
/// # Arguments
/// - `this`: entry object.
/// - `half_turn`: when `1`, adds `-0x8000` in 16-bit arithmetic.
///
/// # Returns
/// The `+0xC2` height, optionally with the half-turn offset.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0xC2..+0xC4` must be readable.
///
/// # Confidence
/// high - the forwarding call and 16-bit addition are literal.
pub unsafe fn d_bc_get_head_saka_move_angle(this: u32, half_turn: u32) -> i32 {
    let mut value = platform::call2(W61_CALL_80070960, this, 0) as i32;
    if half_turn == 1 {
        value = (value as i16).wrapping_add(i16::MIN) as i32;
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80070A40
// ---------------------------------------------------------------------------

/// Probes the two 16-pixel map cells covering a position and classifies them.
///
/// Cell `A` (`0x80070BA0`) and cell `B` (`0x80070BF0`) are probed with the same
/// position. When the `0x800` bit of cell `A` is clear the pair is `2`
/// ("undecided"). Otherwise the low two bits of `x` and `-y` (bits 3) form an
/// index into cell `B`'s byte; a set bit yields `0`, a clear bit yields `1`.
///
/// # Original
/// - Ghidra: `FUN_80070a40` at `0x80070A40` (200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070a40_FUN_80070a40.c`
/// - observed: `uVar1 = FUN_80070ba0(); uVar2 = FUN_80070bf0(param_1,param_2,param_3);`
///   the `uVar1 & 0x800` test, the two bit-3 tests building `uVar1`, and
///   `if ((1 << uVar1 & uVar2 & 0xff) == 0) uVar3 = 1; else uVar3 = 0;`.
///
/// # Arguments
/// - `x`, `y`: world position.
/// - `param_3`: forwarded to both cell probes.
///
/// # Returns
/// `2` when cell `A` reports the `0x800` bit clear, `1` when the selected
/// cell-`B` bit is clear, `0` when it is set.
///
/// # Side effects
/// None; both probes are read-only.
///
/// # Safety
/// The probe callees require the map tables to be initialised.
///
/// # Confidence
/// medium - the arithmetic is literal; the cell geometry and the meaning of the
/// `0x800` bit are inferred from the sibling probe functions.
pub unsafe fn d_bc_check_hit_mame_block(x: f64, y: f64, param_3: u32) -> u32 {
    let cell_a = w61_call_f64_f64_u32(W61_CALL_80070BA0, x, y, param_3);
    let cell_b = w61_call_f64_f64_u32(W61_CALL_80070BF0, x, y, param_3);
    if cell_a & 0x800 == 0 {
        return 2;
    }
    let mut index = u32::from(((x as i32 as u32) & 8) != 0);
    if ((-y) as i32 as u32) & 8 != 0 {
        index |= 2;
    }
    if (1u32 << index) & cell_b & 0xff == 0 {
        1
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80070B10
// ---------------------------------------------------------------------------

/// Reports whether the two-cell probe is blocked.
///
/// # Original
/// - Ghidra: `FUN_80070b10` at `0x80070B10` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070b10_FUN_80070b10.c`
/// - observed: `iVar1 = FUN_80070a40();`, `if (iVar1 == 0) uVar3 = 1;`, then
///   `else if ((iVar1 == 2) && (uVar2 = FUN_80070ba0(...), (uVar2 & 0x819) != 0))`
///   and the final `uVar3 = 0;`.
///
/// # Arguments
/// - `x`, `y`: world position.
/// - `param_3`: forwarded to the probes.
///
/// # Returns
/// `1` when the pair is blocked, `0` when it is clear.
///
/// # Side effects
/// None.
///
/// # Safety
/// Same map-table requirements as [`d_bc_check_hit_mame_block`].
///
/// # Confidence
/// medium - the branches are literal; the blocking interpretation is inferred
/// from the caller's use of the result.
pub unsafe fn d_bc_check_bg_mame_block(x: f64, y: f64, param_3: u32) -> u32 {
    let state = w61_call_f64_f64_u32(W61_CALL_80070A40, x, y, param_3);
    if state == 0 {
        return 1;
    }
    if state == 2 {
        let probe = w61_call_f64_f64_u32(W61_CALL_80070BA0, x, y, param_3);
        if probe & 0x819 != 0 {
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80070BA0
// ---------------------------------------------------------------------------

/// Probes one map cell after quantizing the position to 16-bit coordinates.
///
/// `x` is truncated to `x & 0xFFFF`; `y` is negated before truncation.
///
/// # Original
/// - Ghidra: `FUN_80070ba0` at `0x80070BA0` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070ba0_FUN_80070ba0.c`
/// - observed: `FUN_80070c40((int)param_1 & 0xffff,(int)-param_2 & 0xffff,param_3);`.
///
/// # Arguments
/// - `x`, `y`: world position.
/// - `param_3`: forwarded unchanged.
///
/// # Returns
/// The cell test's word (the export prints the callee as `void`, but the caller
/// at `0x80070A40` consumes its result).
///
/// # Side effects
/// Whatever [`d_bc_get_unit_type_0c40`] does.
///
/// # Safety
/// The cell-test callee reads the shared map tables.
///
/// # Confidence
/// medium - the two masks are literal; the callee is printed `void` but its
/// result is used by the caller, so the return is forwarded.
pub unsafe fn d_bc_get_unit_type(x: f64, y: f64, param_3: u32) -> u32 {
    platform::call3(
        W61_CALL_80070C40,
        (x as i32 as u32) & 0xffff,
        ((-y) as i32 as u32) & 0xffff,
        param_3,
    )
}

// ---------------------------------------------------------------------------
// 0x80070BF0
// ---------------------------------------------------------------------------

/// Second map-cell probe; same quantization as [`d_bc_get_unit_type`].
///
/// # Original
/// - Ghidra: `FUN_80070bf0` at `0x80070BF0` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070bf0_FUN_80070bf0.c`
/// - observed: `FUN_80070c60((int)param_1 & 0xffff,(int)-param_2 & 0xffff,param_3);`.
///
/// # Arguments
/// - `x`, `y`: world position.
/// - `param_3`: forwarded unchanged.
///
/// # Returns
/// The cell test's word.
///
/// # Side effects
/// Whatever [`d_bc_get_unit_kind_0c60`] does.
///
/// # Safety
/// The cell-test callee reads the shared map tables.
///
/// # Confidence
/// medium - the masks are literal and the return is forwarded for the same
/// reason as [`d_bc_get_unit_type`].
pub unsafe fn d_bc_get_unit_kind(x: f64, y: f64, param_3: u32) -> u32 {
    platform::call3(
        W61_CALL_80070C60,
        (x as i32 as u32) & 0xffff,
        ((-y) as i32 as u32) & 0xffff,
        param_3,
    )
}

// ---------------------------------------------------------------------------
// 0x80070C40
// ---------------------------------------------------------------------------

/// Runs cell test A against the global camera owner.
///
/// # Original
/// - Ghidra: `FUN_80070c40` at `0x80070C40` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070c40_FUN_80070c40.c`
/// - observed: `thunk_FUN_80077650(*(undefined4 *)(unaff_r13 + -0x58b0),param_1,param_2,param_3);`.
///
/// # Arguments
/// - `x`, `y`: quantized 16-bit map coordinates.
/// - `param_3`: forwarded test argument.
///
/// # Returns
/// The test word.
///
/// # Side effects
/// Depends on `0x80077650`; the owner is read from `r13-0x58B0`.
///
/// # Safety
/// The camera-owner pointer at [`G_CAMERA_OWNER`] must be non-null and the
/// test tables initialised.
///
/// # Confidence
/// high - the four-argument forwarding call is literal.
pub unsafe fn d_bc_get_unit_type_0c40(x: u32, y: u32, param_3: u32) -> u32 {
    platform::call4(
        W61_CALL_80077650,
        read_u32(G_CAMERA_OWNER),
        x,
        y,
        param_3,
    )
}

// ---------------------------------------------------------------------------
// 0x80070C60
// ---------------------------------------------------------------------------

/// Runs cell test B against the global camera owner.
///
/// # Original
/// - Ghidra: `FUN_80070c60` at `0x80070C60` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070c60_FUN_80070c60.c`
/// - observed: `FUN_80077700(*(undefined4 *)(unaff_r13 + -0x58b0),param_1,param_2,param_3);`.
///
/// # Arguments
/// - `x`, `y`: quantized 16-bit map coordinates.
/// - `param_3`: forwarded test argument.
///
/// # Returns
/// The test word.
///
/// # Side effects
/// Depends on `0x80077700`; the owner is read from `r13-0x58B0`.
///
/// # Safety
/// The camera-owner pointer at [`G_CAMERA_OWNER`] must be non-null and the
/// test tables initialised.
///
/// # Confidence
/// high - the four-argument forwarding call is literal.
pub unsafe fn d_bc_get_unit_kind_0c60(x: u32, y: u32, param_3: u32) -> u32 {
    platform::call4(
        W61_CALL_80077700,
        read_u32(G_CAMERA_OWNER),
        x,
        y,
        param_3,
    )
}

// ---------------------------------------------------------------------------
// 0x80070C80
// ---------------------------------------------------------------------------

/// Reads an optional byte from the linked record's `+0x38C` field.
///
/// # Original
/// - Ghidra: `FUN_80070c80` at `0x80070C80` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070c80_FUN_80070c80.c`
/// - observed: `if (*(int *)(param_1 + 4) != 0)` then
///   `return *(undefined1 *)(*(int *)(param_1 + 4) + 0x38c); return 0;`.
///
/// # Arguments
/// - `this`: entry object.
///
/// # Returns
/// The byte at `[this+4]+0x38C`, or `0` when `[this+4]` is null.
///
/// # Side effects
/// None.
///
/// # Safety
/// If `[this+4]` is non-null, `[this+4]+0x38C` must be readable.
///
/// # Confidence
/// high - the null test and the single byte load are literal.
pub unsafe fn d_bc_get_actor_kind(this: usize) -> u8 {
    let linked = DBc::at(this).unk_4() as usize;
    if linked != 0 {
        DActor::at(linked).kind()
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x80070CB0
// ---------------------------------------------------------------------------

/// Reports whether any bit in the object's `+0x88` mask `0x1FE000` is set.
///
/// # Original
/// - Ghidra: `FUN_80070cb0` at `0x80070CB0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070cb0_FUN_80070cb0.c`
/// - observed: `return -(*(uint *)(param_1 + 0x88) & 0x1fe000) >> 0x1f;`.
///
/// # Arguments
/// - `this`: entry object.
///
/// # Returns
/// `1` when at least one of bits 13..20 is set, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x88..+0x8C` must be readable.
///
/// # Confidence
/// high - a single mask, negation and shift.
pub unsafe fn d_bc_is_foot(this: usize) -> u32 {
    u32::from((crate::game::layouts::DBc::at(this as usize).unk_88() & 0x1fe000) != 0)
}

// ---------------------------------------------------------------------------
// 0x80070CD0
// ---------------------------------------------------------------------------

/// Applies the owner record's status bits to the current object.
///
/// The function takes the current object from the incoming `r3` and the id
/// from the incoming `r4`. It copies the
/// owner's `+0x30` byte into the local flag word, optionally sets bit `0`
/// when `0x80056900` rejects the id, and runs `0x800D9940`. On success it sets
/// `0x8000` (and, when [`d_bc_get_saka_type`] reports a non-zero band, `0xC000`) in
/// both the local result and `this+0x88`, then mirrors four bits from the
/// record returned by `0x800D9900`:
///
/// | record `+0x3C` bit | result bit | `this+0x88` bit |
/// |---|---|---|
/// | `0x8000` | `0x40000` | `0x40000` |
/// | `0x20000` | `0x80000` | `0x80000` |
/// | `0x40000` | `0x100000` | `0x100000` |
/// | `0x100000` | `0x20000` | `0x20000` |
///
/// Finally `0x80056CF0` marks byte `+0x46`, byte `+0x47` feeds
/// [`d_bc_check_foot_attr`], and record bit `0x200` clears both `0x4000` masks before
/// `+0x58` is zeroed. The local word is published through `0x802DCDC0`.
///
/// # Original
/// - Ghidra: `FUN_80070cd0` at `0x80070CD0` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070cd0_FUN_80070cd0.c`
/// - observed: the packed `uVar6 = FUN_802dcd74();`, `iVar1 = (int)(uVar6 >> 0x20)`,
///   the four `+0x3C` bit tests, the `0x80056CF0(...,0x1c)` test, the
///   `0x80070650(iVar1,(uint)*(byte *)(iVar2 + 0x47) << 0x10)` call and the
///   closing `FUN_802dcdc0(uVar4);`.
/// - Removed: the modelled `_savegpr_27` prologue call (`0x802DCD74`) and the modelled
///   `_restgpr_27` epilogue call (`0x802DCDC0`).
///   `this` is the incoming `r3` and `handle` the incoming `r4`.
///
/// # Arguments
/// - `_param_1`: the current object (`r3`).
/// - `_param_2`: the current id (`r4`).
/// - `param_3`: forwarded to `0x800D9940`.
///
/// # Returns
/// The accumulated status word.
///
/// # Side effects
/// Updates `this+0x88`, `this+0x58` and record bytes `+0x46`/flags, and calls
/// the four external helpers.
///
/// # Safety
/// The object in `_param_1` must be live, its `+0x50` owner (when
/// non-null) must be valid, and the record returned by `0x800D9900` (when
/// non-null) must be readable/writable at `+0x3C..+0x48`.
///
/// # Confidence
/// medium - every mask and store is literal; the object/id split is the
/// incoming `r3`/`r4` pair and the helper roles are inferred.
pub unsafe fn d_bc_check_ride_player(_param_1: u32, _param_2: u32, param_3: u32) -> u32 {
    let this = _param_1 as usize;
    let handle = _param_2;
    let mut result = 0u32;
    let owner = crate::game::layouts::DBc::at(this as usize).unk_50();
    if owner != 0 {
        let mut flags = SBcLinkedS::at(owner as usize).unk_30();
        if platform::call1(W61_CALL_80056900, handle) == 0 {
            flags |= 1;
        }
        let loaded = platform::call4(
            W61_CALL_800D9940,
            owner,
            param_3,
            flags as u32,
            0,
        );
        if loaded != 0 && flags & 1 == 0 {
            result = 0x8000;
            crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x8000);
            if platform::call1(W61_CALL_80070760, this as u32) != 0 {
                result = 0xc000;
                crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x4000);
            }
            let sub = platform::call1(W61_CALL_800D9900, owner) as usize;
            if sub != 0 {
                let bits = SBcSubRecordS::at(sub).unk_3c();
                if bits & 0x8000 != 0 {
                    result |= 0x40000;
                    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x40000);
                }
                if bits & 0x20000 != 0 {
                    result |= 0x80000;
                    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x80000);
                }
                if bits & 0x40000 != 0 {
                    result |= 0x100000;
                    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x100000);
                }
                if bits & 0x100000 != 0 {
                    result |= 0x20000;
                    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x20000);
                }
                if platform::call2(W61_CALL_80056CF0, handle, 0x1c) != 0 {
                    SBcSubRecordS::at(sub).set_unk_46(SBcSubRecordS::at(sub).unk_46() | 1);
                }
                if SBcSubRecordS::at(sub).unk_47() != 0 {
                    platform::call2(
                        W61_CALL_80070650,
                        this as u32,
                        (SBcSubRecordS::at(sub).unk_47() as u32) << 16,
                    );
                }
                if bits & 0x200 != 0 {
                    result &= 0xffff_3fff;
                    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() & 0xffff_3fff);
                }
                crate::game::layouts::DBc::at(this as usize).set_unk_58(0);
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80075090
// ---------------------------------------------------------------------------

/// Links one scroll layer into the child chains of its two parents and resets
/// its bookkeeping words.
///
/// For each of the two parent pointers at `+0x58`/`+0x5C` the layer is pushed
/// onto the parent's `+0x0C`/`+0x10` chain when that parent is marked
/// "attached" (`+0xDC == 1`); the previous chain head is kept at `+0x6C`/
/// `+0x70`. The two children at `+0x64`/`+0x68` are re-parented through
/// `0x800751C0` and finally `0x80075070` publishes the node.
///
/// # Original
/// - Ghidra: `FUN_80075090` at `0x80075090` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075090_FUN_80075090.c`
/// - observed: the two `+0xdc == 1` guards, the `+0x6c`/`+0x70` saves, the
///   `+0x74..+0x84` clears, the `i < 2` loop over `+0x64`/`+0x68` with the
///   `FUN_800751c0(param_1,iVar4,*(iVar4+0x14))` call, and `FUN_80075070`.
///
/// # Arguments
/// - `this`: scroll-layer node being inserted.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the node's chain words and the two parents' chain heads, and the
/// children's `+0x14` parent word.
///
/// # Safety
/// `this` must be a writable layer node; each non-null parent/child must be
/// readable through `+0xDC`.
///
/// # Confidence
/// high - every offset, guard and store is literal; only the words
/// "parent"/"child" are inferred from the link directions.
pub unsafe fn d_bc_check_link(this: usize) {
    crate::game::layouts::DBc::at(this as usize).set_unk_6c(0);
    let mut parent = crate::game::layouts::DBc::at(this as usize).unk_58() as usize;
    if parent != 0 && DBgCtr::at(parent).is_entered() == 1 {
        crate::game::layouts::DBc::at(this as usize).set_unk_6c(DBgCtr::at(parent).first_rider());
        DBgCtr::at(parent).set_first_rider(this as u32);
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_70(0);
    parent = crate::game::layouts::DBc::at(this as usize).unk_5c() as usize;
    if parent != 0 && DBgCtr::at(parent).is_entered() == 1 {
        crate::game::layouts::DBc::at(this as usize).set_unk_70(DBgCtr::at(parent).unk_10());
        DBgCtr::at(parent).set_unk_10(this as u32);
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_74(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_78(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_80(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_7c(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_84(0);
    for index in 0..2usize {
        let child = crate::game::layouts::RecDBcCheckLinkThis::at(this as usize).unk_64(index) as usize;
        if child != 0
            && DBgCtr::at(child).is_entered() == 1
            && platform::call3(
                0x8007_51C0,
                this as u32,
                child as u32,
                DBgCtr::at(child).unk_14(),
            ) != 0
        {
            DBgCtr::at(child).set_unk_14(this as u32);
        }
    }
    platform::call1(0x8007_5070, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800705B0
// ---------------------------------------------------------------------------

/// Returns the owner object recorded at `+0x04`, or the player object that the
/// byte at `+0x99` selects.
///
/// `+0x99 == 0xFF` means "no per-player owner": the raw `+0x04` word is
/// returned unchanged. Any other value is passed as a signed player index to
/// `0x8005F900`, whose result replaces it.
///
/// # Original
/// - Ghidra: `FUN_800705b0` at `0x800705B0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800705b0_FUN_800705b0.c`
/// - observed: `uVar2 = *(undefined4 *)(param_1 + 4);`, the
///   `*(char *)(param_1 + 0x99) != -1` guard, `cVar1 = FUN_80070530();` and
///   `uVar2 = FUN_8005f900((int)cVar1);`.
///
/// # Arguments
/// - `this`: owner record; only `+0x04` and the signed byte at `+0x99` are read.
///
/// # Returns
/// The `+0x04` word, or the player object named by `+0x99`.
///
/// # Side effects
/// None in this function; `0x80070530` and `0x8005F900` may have their own.
///
/// # Safety
/// `this` must be readable through `+0x99`.
///
/// # Confidence
/// medium - the guard and both stores are literal; the `0x80070530` argument
/// list is not printed by the export, so only its low byte is used as the index.
pub unsafe fn d_bc_get_actor(this: usize, f1: f32) -> u32 {
    let mut value = DBc::at(this).unk_4();
    if crate::game::layouts::DBc::at(this as usize).unk_99() != 0xff {
        // 0x800705D0: r3 = this, r4 = the word at +4 (loaded at 0x800705C0) and the
        // caller's f1 all reach 0x80070530.
        let call = crate::platform::guest_fn!(W83_CALL_80070530, fn(u32, u32, f32) -> u32);
        let raw = call(this as u32, value, f1) as u8;
        value = platform::call1(W83_CALL_8005F900, raw as i8 as i32 as u32);
    }
    value
}

// ---------------------------------------------------------------------------
// 0x80070720
// ---------------------------------------------------------------------------

/// Reads the tag byte packed into the high half of the `+0xA0` word.
///
/// # Original
/// - Ghidra: `FUN_80070720` at `0x80070720` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070720_FUN_80070720.c`
/// - observed: `return *(uint *)(param_1 + 0xa0) >> 0x10 & 0xff;`.
///
/// # Arguments
/// - `this`: owner record; the packed word is at `+0xA0`.
///
/// # Returns
/// Bits `16..23` of `+0xA0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable through `+0xA3`.
///
/// # Confidence
/// high - the shift, the mask and the offset are literal.
pub unsafe fn d_bc_get_foot_attr(this: usize) -> u32 {
    (crate::game::layouts::DBc::at(this as usize).unk_a0() >> 16) & 0xff
}

// ---------------------------------------------------------------------------
// 0x80070730
// ---------------------------------------------------------------------------

/// Reads the tag byte packed into the high half of the `+0xA8` word.
///
/// This is the lighter partner slot written by `0x800706A0`, mirroring
/// [`d_bc_get_foot_attr`] on the heavier `+0xA0` word.
///
/// # Original
/// - Ghidra: `FUN_80070730` at `0x80070730` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070730_FUN_80070730.c`
/// - observed: `return *(uint *)(param_1 + 0xa8) >> 0x10 & 0xff;`.
///
/// # Arguments
/// - `this`: owner record; the packed word is at `+0xA8`.
///
/// # Returns
/// Bits `16..23` of `+0xA8`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable through `+0xAB`.
///
/// # Confidence
/// high - the shift, the mask and the offset are literal.
pub unsafe fn d_bc_get_head_attr(this: usize) -> u32 {
    (crate::game::layouts::DBc::at(this as usize).unk_a8() >> 16) & 0xff
}

// ---------------------------------------------------------------------------
// 0x80070CA0
// ---------------------------------------------------------------------------

/// Returns the two high status bits of the `+0x88` word, unmasked to their own
/// positions.
///
/// Only bits `0x8000` and `0x10000` survive; the result is non-zero exactly when
/// one of them is set.
///
/// # Original
/// - Ghidra: `FUN_80070ca0` at `0x80070CA0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070ca0_FUN_80070ca0.c`
/// - observed: `return *(uint *)(param_1 + 0x88) & 0x18000;`.
///
/// # Arguments
/// - `this`: owner record; the status word is at `+0x88`.
///
/// # Returns
/// `+0x88 & 0x18000`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable through `+0x8B`.
///
/// # Confidence
/// high - the mask and the offset are literal.
pub unsafe fn d_bc_check_ride(this: usize) -> u32 {
    crate::game::layouts::DBc::at(this as usize).unk_88() & 0x18000
}

// ---------------------------------------------------------------------------
// 0x80070E70
// ---------------------------------------------------------------------------

/// Accumulates the status bits of one owner into a single word.
///
/// The result starts from the `0x8006DB30` word, OR-s in the
/// [`d_bc_check_ride_player`] status pass, sets `0x8000` when `0x80056CF0(param_2, 0x14)`
/// reports a hit, and finally OR-s in the `0x8006EF40` follow-up.
///
/// # Original
/// - Ghidra: `FUN_80070e70` at `0x80070E70` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070e70_FUN_80070e70.c`
/// - observed: `uVar1 = FUN_8006db30();`,
///   `uVar2 = FUN_80070cd0(param_1,param_2,uVar1);`, `uVar1 = uVar1 | uVar2;`,
///   the `FUN_80056cf0(param_2,0x14) != 0` arm setting `0x8000`, and
///   `uVar2 = FUN_8006ef40(param_1,uVar1);` before the final `|`.
///
/// # Arguments
/// - `param_1`: owner record handed to the status pass and the follow-up.
/// - `param_2`: subject word tested by `0x80056CF0` with tag `0x14`.
///
/// # Returns
/// The OR of the four contributions.
///
/// # Side effects
/// Whatever the four callees do; this function writes nothing itself.
///
/// # Safety
/// `param_1` must be a live owner record for the callees.
///
/// # Confidence
/// medium - every call, constant and OR is literal, but `0x8006DB30` is printed
/// without arguments, so its inputs are unknown.
pub unsafe fn d_bc_check_bg_plr_ud(param_1: u32, param_2: u32) -> u32 {
    // dBc_c::checkFoot(this): r3 in, r3 out (`call_u64` passed no `this` and kept r4).
    let seed = platform::call1(W83_CALL_8006DB30, param_1);
    let status = platform::call3(W83_CALL_80070CD0, param_1, param_2, seed);
    let mut flags = seed | status;
    if platform::call2(W61_CALL_80056CF0, param_2, 0x14) != 0 {
        flags |= 0x8000;
    }
    let extra = platform::call2(W83_CALL_8006EF40, param_1, flags);
    flags | extra
}

// ---------------------------------------------------------------------------
// 0x800713B0
// ---------------------------------------------------------------------------

/// Tests whether the owner may enter the map through its linked record.
///
/// The owner needs a map handle at `+0x50`, a non-zero low status bit pair and
/// the `0x8000` bit. When the linked record's `+0x2F` byte is `4` the two edge
/// bytes `+0x40`/`+0x70` select which status bit allows an immediate `1`. In
/// every other case the `0x800D9A30` query is run with `tag & 0x1F6000` and a
/// "probe was empty" flag; a miss clears `0x8000` from `+0x88`.
///
/// # Original
/// - Ghidra: `FUN_800713b0` at `0x800713B0` (280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800713b0_FUN_800713b0.c`
/// - observed: the `+0x50`/`+0x88` guards, the `+0x2F == 4` arm with the
///   `(short)([+0x40] - [+0x70]) < 1` comparison and the two `& 2`/`& 1` tests,
///   then `FUN_80056900(param_2)`, the four-argument `FUN_800d9a30` call and
///   `*(uint *)(param_1 + 0x88) & 0xffff7fff`.
///
/// # Arguments
/// - `this`: owner record carrying the map handle and status word.
/// - `param_2`: subject word handed to `0x80056900`.
/// - `param_3`: tag masked with `0x1F6000` before the query.
///
/// # Returns
/// `1` once the query path is entered, `0` when the owner cannot enter.
///
/// # Side effects
/// May clear bit `0x8000` of `+0x88`; calls into the map manager.
///
/// # Safety
/// `this` must be readable through `+0x8B`; the linked record must be live when
/// `+0x2F == 4`.
///
/// # Confidence
/// medium - the masks, offsets and branches are literal; the roles of
/// `+0x40`/`+0x70` (edge positions) and `0x800D9A30` are inferred from use.
pub unsafe fn d_bc_check_ride_again(this: usize, param_2: u32, param_3: u32) -> u32 {
    let linked = crate::game::layouts::DBc::at(this as usize).unk_50() as usize;
    if linked == 0 {
        return 0;
    }
    let flags = crate::game::layouts::DBc::at(this as usize).unk_88();
    if (flags & 3) == 0 || (flags & 0x8000) == 0 {
        return 0;
    }
    if SBcLinkedS::at(linked).unk_2f() == 4 {
        let record = platform::call1(W61_CALL_800D9900, linked as u32) as usize;
        if record != 0 {
            let leading = SBcSubRecordS::at(record).unk_40() as i16 as i32;
            let trailing = SBcSubRecordS::at(record).unk_70() as i16 as i32;
            if ((leading - trailing) as i16 as i32) < 1 {
                if (flags & 2) != 0 && (flags & 0x80) == 0 {
                    return 1;
                }
            } else if (flags & 1) != 0 && (flags & 0x40) == 0 {
                return 1;
            }
        }
    }
    let probe = platform::call1(W61_CALL_80056900, param_2);
    let hit = platform::call4(
        W83_CALL_800D9A30,
        linked as u32,
        param_3 & 0x1f_6000,
        (probe == 0) as u32,
        0,
    );
    if hit == 0 {
        // 0x8007149C: +0x88 is read again here.
        crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() & 0xffff_7fff);
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800731E0
// ---------------------------------------------------------------------------

/// Records the owner pointer and the offset of a world point from that owner's
/// origin.
///
/// `+0x58` receives the owner, `+0x34`/`+0x38` the x/y difference between the
/// supplied point and the owner's `+0x58`/`+0x5C` position.
///
/// # Original
/// - Ghidra: `FUN_800731e0` at `0x800731E0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800731e0_FUN_800731e0.c`
/// - observed: `*(int *)(param_1 + 0x58) = param_2;`,
///   `*(float *)(param_1 + 0x34) = *param_3 - *(float *)(param_2 + 0x58);` and
///   the `+0x38`/`+0x5C` twin with `fVar1 = param_3[1]`.
///
/// # Arguments
/// - `this`: record that stores the offset.
/// - `owner`: object whose `+0x58`/`+0x5C` pair is the origin.
/// - `point`: two-float world position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x58`, `+0x34` and `+0x38` of `this`.
///
/// # Safety
/// `this` must be writable through `+0x5B`, and `point`/`owner` readable.
///
/// # Confidence
/// high - the three stores and both source offsets are literal.
pub unsafe fn d_bc_set_ride_on_obj_bg(this: usize, owner: usize, point: usize) {
    let m_vec2 = MVec2::at(point);
    let bg_ctr = DBgCtr::at(owner);
    crate::game::layouts::DBc::at(this as usize).set_unk_58(owner as u32);
    let x = m_vec2.x();
    let y = m_vec2.y();
    crate::game::layouts::DBc::at(this as usize).set_unk_34(x - bg_ctr.center().x());
    crate::game::layouts::DBc::at(this as usize).set_unk_38(y - bg_ctr.center().y());
}

// ---------------------------------------------------------------------------
// 0x80073B40
// ---------------------------------------------------------------------------

/// Probes the world around one angle, trying three scan positions.
///
/// The search starts at `0.0f`, then at the scene's `+0x8FEA0` bound, then at
/// the negated bound; the first position that reports a hit stops the chain.
///
/// # Original
/// - Ghidra: `FUN_80073b40` at `0x80073B40` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80073b40_FUN_80073b40.c`
/// - observed: `iVar1 = FUN_80073fc0((double)*(float *)(unaff_r2 + -0x7440));`
///   then the `+0x8fea0` and `-(+0x8fea0)` retries, both with `param_1`/
///   `param_2`, and the two `if (iVar1 == 0)` guards.
///
/// # Arguments
/// - `param_1`, `param_2`: forwarded to every probe.
///
/// # Returns
/// The hit flag returned by the first matching `0x80073FC0` probe, or `0`.
///
/// # Side effects
/// Whatever `0x80073FC0` writes for a hit.
///
/// # Safety
/// The scene owner at `r13-0x58B0` must be live.
///
/// # Confidence
/// high - the three probes, two guards, and propagated `r3` return are literal.
pub unsafe fn d_bc_check_obj_head_loop(param_1: u32, param_2: u32) -> u32 {
    let mut hit = w91_call_f64_u32_u32(
        W91_CALL_80073FC0,
        read_f32(W91_F_ZERO) as f64,
        param_1,
        param_2,
    );
    if hit == 0 {
        let scene = read_u32(G_CAMERA_OWNER) as usize;
        let bound = DBg::at(scene).max_screen_width() as f64;
        hit = w91_call_f64_u32_u32(W91_CALL_80073FC0, bound, param_1, param_2);
    }
    if hit == 0 {
        let scene = read_u32(G_CAMERA_OWNER) as usize;
        let bound = DBg::at(scene).max_screen_width() as f64;
        hit = w91_call_f64_u32_u32(W91_CALL_80073FC0, -bound, param_1, param_2);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x800743D0
// ---------------------------------------------------------------------------

/// Three-argument version of [`d_bc_check_obj_head_loop`].
///
/// Same "0, +bound, -bound" probe chain, but each attempt forwards three words
/// to `0x80074AF0` instead of two.
///
/// # Original
/// - Ghidra: `FUN_800743d0` at `0x800743D0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800743d0_FUN_800743d0.c`
/// - observed: the three `FUN_80074af0` calls, the `-0x7440` seed, the
///   `+0x8fea0` midpoint and the negated third call carrying `param_1`,
///   `param_2` and `param_3`.
///
/// # Arguments
/// - `param_1`, `param_2`, `param_3`: forwarded to every probe.
///
/// # Returns
/// The hit flag returned by the first matching `0x80074AF0` probe, or `0`.
///
/// # Side effects
/// Whatever `0x80074AF0` writes for a hit.
///
/// # Safety
/// The scene owner at `r13-0x58B0` must be live.
///
/// # Confidence
/// high - the three probes, two guards, and propagated `r3` return are literal.
pub unsafe fn d_bc_check_obj_wall_loop(param_1: u32, param_2: u32, param_3: u32) -> u32 {
    let mut hit = w91_call_f64_u32_u32_u32(
        W91_CALL_80074AF0,
        read_f32(W91_F_ZERO) as f64,
        param_1,
        param_2,
        param_3,
    );
    if hit == 0 {
        let scene = read_u32(G_CAMERA_OWNER) as usize;
        let bound = DBg::at(scene).max_screen_width() as f64;
        hit = w91_call_f64_u32_u32_u32(W91_CALL_80074AF0, bound, param_1, param_2, param_3);
    }
    if hit == 0 {
        let scene = read_u32(G_CAMERA_OWNER) as usize;
        let bound = DBg::at(scene).max_screen_width() as f64;
        hit = w91_call_f64_u32_u32_u32(W91_CALL_80074AF0, -bound, param_1, param_2, param_3);
    }
    hit
}

// ---------------------------------------------------------------------------
// 0x80072DB0
// ---------------------------------------------------------------------------

/// Decodes one trigger record into three world coordinates.
///
/// The record lives at `[this+8]`. Its first word is a shape selector: bit 0
/// clear means the words at `+4`/`+8` are a box corner and are emitted twice,
/// bit 0 set means the ordered span `+4`/`+8` is emitted ascending with `+0xC`
/// as the third coordinate.
///
/// # Original
/// - Ghidra: `FUN_80072db0` at `0x80072DB0` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072db0_FUN_80072db0.c`
/// - observed: the `+8` null guard, `(*puVar2 & 1)` on the record word, the
///   `(int)puVar2[1] < (int)puVar2[2]` swap and the five
///   `CONCAT44(0x43300000, ... ^ 0x80000000)` conversions divided by the
///   `0x8042BC74` float.
///
/// # Arguments
/// - `this`: owner object; `+8` holds the record pointer.
/// - `out`: destination for the three coordinates.
///
/// # Returns
/// `1` when a record was decoded, `0` when `+8` is null.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// `this` must be readable at `+8` and `out` writable for 12 bytes.
///
/// # Confidence
/// medium - the selector, the swap and the five stores are literal; the fixed
/// point scale and the shape meaning are inferred from the arithmetic.
pub unsafe fn d_bc_get_foot_ofs(this: usize, out: usize) -> u32 {
    let m_vec3 = MVec3::at(out);
    let record = DBc::at(this).unk_8() as usize;
    if record == 0 {
        return 0;
    }
    let sensor = SBcSensorS::at(record);
    if sensor.unk_0() & 1 == 0 {
        m_vec3.set_x(w91_fixed_to_f32(sensor.unk_4()));
        m_vec3.set_y(w91_fixed_to_f32(sensor.unk_4()));
        m_vec3.set_z(w91_fixed_to_f32(sensor.unk_8()));
    } else {
        if sensor.unk_4() < sensor.unk_8() {
            m_vec3.set_x(w91_fixed_to_f32(sensor.unk_4()));
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_8()));
        } else {
            m_vec3.set_x(w91_fixed_to_f32(sensor.unk_8()));
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_4()));
        }
        m_vec3.set_z(w91_fixed_to_f32(sensor.unk_c()));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80072F10
// ---------------------------------------------------------------------------

/// Decodes the trigger record at `[this+0xC]`.
///
/// The body is byte-for-byte the same as [`d_bc_get_foot_ofs`] apart from the record
/// pointer it follows: this one reads `+0xC` instead of `+8`.
///
/// # Original
/// - Ghidra: `FUN_80072f10` at `0x80072F10` (344 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072f10_FUN_80072f10.c`
/// - observed: `puVar2 = *(uint **)(param_1 + 0xc);`, the same `& 1` selector
///   and the same five fixed-point conversions.
///
/// # Arguments
/// - `this`: owner object; `+0xC` holds the record pointer.
/// - `out`: destination for the three coordinates.
///
/// # Returns
/// `1` when a record was decoded, `0` when `+0xC` is null.
///
/// # Side effects
/// Writes three floats through `out`.
///
/// # Safety
/// `this` must be readable at `+0xC` and `out` writable for 12 bytes.
///
/// # Confidence
/// medium - identical shape to [`d_bc_get_foot_ofs`], which carries the caveat.
pub unsafe fn d_bc_get_head_ofs(this: usize, out: usize) -> u32 {
    let m_vec3 = MVec3::at(out);
    let record = crate::game::layouts::DBc::at(this as usize).unk_c() as usize;
    if record == 0 {
        return 0;
    }
    let sensor = SBcSensorS::at(record);
    if sensor.unk_0() & 1 == 0 {
        m_vec3.set_x(w91_fixed_to_f32(sensor.unk_4()));
        m_vec3.set_y(w91_fixed_to_f32(sensor.unk_4()));
        m_vec3.set_z(w91_fixed_to_f32(sensor.unk_8()));
    } else {
        if sensor.unk_4() < sensor.unk_8() {
            m_vec3.set_x(w91_fixed_to_f32(sensor.unk_4()));
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_8()));
        } else {
            m_vec3.set_x(w91_fixed_to_f32(sensor.unk_8()));
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_4()));
        }
        m_vec3.set_z(w91_fixed_to_f32(sensor.unk_c()));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80073070
// ---------------------------------------------------------------------------

/// Decodes the trigger record at `[this+0x10]` and optionally mirrors it.
///
/// The selector is again bit 0 of the record's first word, but the branches
/// differ from [`d_bc_get_foot_ofs`]: the square case repeats `+8` twice, and the
/// spanned case takes its third coordinate from `+0xC` before sorting `+4`
/// and `+8` into the first two slots. A non-zero `mirror` replaces the x
/// coordinate with `-x - 1.0f` (the `0x8042BC68` one).
///
/// # Original
/// - Ghidra: `FUN_80073070` at `0x80073070` (356 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80073070_FUN_80073070.c`
/// - observed: `puVar2 = *(uint **)(param_1 + 0x10);`, the two `& 1` arms, the
///   ordered `puVar2[1] < puVar2[2]` write, and
///   `if (param_3 != 0) { *param_2 = -*param_2 - 1.0f; }`.
///
/// # Arguments
/// - `this`: owner object; `+0x10` holds the record pointer.
/// - `out`: destination for the three coordinates.
/// - `mirror`: non-zero to mirror the x coordinate.
///
/// # Returns
/// `1` when a record was decoded, `0` when `+0x10` is null.
///
/// # Side effects
/// Writes three floats through `out`, possibly four times.
///
/// # Safety
/// `this` must be readable at `+0x10` and `out` writable for 12 bytes.
///
/// # Confidence
/// medium - the branches and the mirror expression are literal; the fixed-point
/// scale matches the two neighbours.
pub unsafe fn d_bc_get_wall_ofs(this: usize, out: usize, mirror: u32) -> u32 {
    let m_vec3 = MVec3::at(out);
    let record = crate::game::layouts::DBc::at(this as usize).unk_10() as usize;
    if record == 0 {
        return 0;
    }
    let sensor = SBcSensorS::at(record);
    if sensor.unk_0() & 1 == 0 {
        m_vec3.set_x(w91_fixed_to_f32(sensor.unk_4()));
        m_vec3.set_y(w91_fixed_to_f32(sensor.unk_8()));
        m_vec3.set_z(w91_fixed_to_f32(sensor.unk_8()));
    } else {
        m_vec3.set_x(w91_fixed_to_f32(sensor.unk_c()));
        if sensor.unk_4() < sensor.unk_8() {
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_4()));
            m_vec3.set_z(w91_fixed_to_f32(sensor.unk_8()));
        } else {
            m_vec3.set_y(w91_fixed_to_f32(sensor.unk_8()));
            m_vec3.set_z(w91_fixed_to_f32(sensor.unk_4()));
        }
    }
    if mirror != 0 {
        m_vec3.set_x(-m_vec3.x() - read_f32(W91_F_ONE));
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80075560
// ---------------------------------------------------------------------------

/// Finds the first solid cell above (or below) a vertical probe line.
///
/// The line starts at `y - ceiling_pad`, is clipped to the area's `+0x8FEC4`
/// height and is walked upwards one `4.0f` step at a time through
/// `0x800EB930`. A hit with status `0..2` or `3..5` records the effect position
/// in the `r13-0x58D0` globals; otherwise the walk is repeated downwards with
/// `0x80070BA0` and the `0x200` bit. The final height is written through `out`.
///
/// # Original
/// - Ghidra: `FUN_80075560` at `0x80075560` (488 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075560_FUN_80075560.c`
/// - observed: the `+0x9002C` area byte, the `+0x8FEC4` clip, the
///   `FUN_800eb930(global, &x, &pair, &height, &halfwords, param_3)` call, the
///   `uVar2 - 3 < 3 || uVar2 < 3` test, the four `r13-0x58D0..-0x58C8` stores,
///   the `0x80070ba0` `0x200` arm and the `dVar6 < (double)local_64` loop.
///
/// # Arguments
/// - `x`, `y`: probe line origin (floats in `f1`/`f2`).
/// - `param_3`: collision layer mask.
/// - `out`: optional float receiving the hit height.
///
/// # Returns
/// `0` none, `1` the `0x200` bit hit, `2` an effect-area hit, or the area byte
/// returned by the first stage.
///
/// # Side effects
/// Writes the `r13-0x58D0`, `-0x58CC`, `-0x58C8` globals and `out`.
///
/// # Safety
/// The camera owner and the two callees must be live; `out` may be null.
///
/// # Confidence
/// medium - the two loops and all stores are literal; the `0x200` bit and the
/// status ranges are inferred to mean "solid" and "effect area".
pub unsafe fn d_bc_check_water_face(x: f32, mut y: f32, param_3: u32, out: usize) -> u8 {
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let mut ceiling = y - read_f32(W96_F_CEILING_PAD);
    write_u32(SDA_BASE - 0x58D4, 0);
    let area = DBg::at(camera).unk_9002c();
    let mut result = 0u8;
    if area != 0 && ceiling < DBg::at(camera).unk_8fec4() {
        ceiling = DBg::at(camera).unk_8fec4();
        result = area;
    }
    let mut probe = crate::platform::GuestLocal::new( [0u32; 2]);
    write_f32(probe.as_mut_ptr() as usize, x);
    let mut effect = crate::platform::GuestLocal::new( [0f32; 2]);
    let mut height = crate::platform::GuestLocal::<f32>::new( 0f32);
    let mut halfwords = crate::platform::GuestLocal::new( [0u16; 2]);
    let mut walk_y = y;
    while walk_y > ceiling {
        crate::game::layouts::RecDBcCheckWaterFaceAsMutPtr::at(probe.as_mut_ptr() as usize).set_unk_4( walk_y);
        let status = platform::call6(
            0x800E_B930,
            read_u32(SDA_BASE - 0x5580),
            probe.as_mut_ptr() as u32,
            effect.as_mut_ptr() as u32,
            (height.as_mut_ptr() as *mut f32) as u32,
            halfwords.as_mut_ptr() as u32,
            param_3,
        ) as u8 as i8 as u32;
        if status != 0xffff_ffff {
            if status.wrapping_sub(3) < 3 || status < 3 {
                result = 2;
                write_u32(SDA_BASE - 0x58D0, effect[0].to_bits());
                write_u32(SDA_BASE - 0x58CC, effect[1].to_bits());
                write_u16(SDA_BASE - 0x58C8, halfwords[0]);
                write_u32(SDA_BASE - 0x58D4, 2);
            }
            ceiling = *height;
            break;
        }
        walk_y -= read_f32(W33_F_PROBE_STEP_BACK);
    }
    loop {
        if y <= ceiling {
            break;
        }
        let probe_bits = crate::platform::in_frame(0x8007_0BA0, || d_bc_get_unit_type(x as f64, y as f64, param_3));
        if probe_bits & 0x200 != 0 {
            result = 1;
            ceiling = -((y as i32) & 0xfff0) as f32;
            break;
        }
        y -= read_f32(W33_F_PROBE_STEP_BACK);
    }
    if result != 0 {
        if out != 0 {
            write_f32(out, ceiling);
        }
        if result != 2 {
            write_u32(SDA_BASE - 0x58D4, 0);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80076530
// ---------------------------------------------------------------------------

/// Classifies how far a probe point sits above the ground.
///
/// The point is passed to `0x800757B0`, which returns the ground height in
/// `local_28` (with the scene's `+0x9003C` fallback). The difference `y -
/// ground` is written through `out` and classified into four tiers by the three
/// small-data thresholds.
///
/// # Original
/// - Ghidra: `FUN_80076530` at `0x80076530` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80076530_FUN_80076530.c`
/// - observed: the `FUN_800757b0(&local_24, &local_28, param_3, param_4,
///   0xffffffff)` call, the `+0x9003C` fallback, the `param_2 - local_28`
///   difference and the `r2-0x743C`/`r2-0x73B0` tier tests.
/// - observed: the `GQR0`/`ldexpf` guards are load-format artefacts.
///
/// # Arguments
/// - `x`, `y`: probe point (floats in `f1`/`f2`).
/// - `param_3`, `param_4`: forwarded to `0x800757B0`.
/// - `out`: optional height difference.
///
/// # Returns
/// `0`..`3`, from "at/below ground" up to the top tier.
///
/// # Side effects
/// Writes `out` when non-null.
///
/// # Safety
/// The scene owner and `0x800757B0` must be live.
///
/// # Confidence
/// medium - the fallback and all comparisons are literal; the tier meanings are
/// inferred from the thresholds.
pub unsafe fn d_bc_check_water_depth(x: f32, y: f32, param_3: u32, param_4: u32, out: usize) -> u32 {
    let mut seed = crate::platform::GuestLocal::new( [0u32; 4]);
    write_f32(seed.as_mut_ptr() as usize, x);
    crate::game::layouts::RecDBcCheckWaterDepthAsMutPtr::at(seed.as_mut_ptr() as usize).set_unk_4( y);
    seed[2] = read_u32(W96_F_SEED_W);
    let mut ground = crate::platform::GuestLocal::<f32>::new( 0f32);
    let hit = platform::call5(
        0x8007_57B0,
        seed.as_mut_ptr() as u32,
        (ground.as_mut_ptr() as *mut f32) as u32,
        param_3,
        param_4,
        0xffff_ffff,
    );
    if hit == 0 {
        let camera = read_u32(G_CAMERA_OWNER) as usize;
        *ground = DBg::at(camera).unk_9003c() - read_f32(W96_F_FALLBACK_DROP);
    }
    let delta = y - *ground;
    if out != 0 {
        write_f32(out, delta);
    }
    if delta > read_f32(W91_F_ZERO) {
        if delta <= read_f32(W91_F_ZERO) || delta > read_f32(W96_F_STEP_TIER) {
            if delta <= read_f32(W96_F_STEP_TIER) || delta > read_f32(W96_F_TIER_HIGH) {
                3
            } else {
                2
            }
        } else {
            1
        }
    } else {
        0
    }
}

/// Foot test for enemies: runs the foot test and then handles what the special
/// tile under the actor needs (including a puff effect).
///
/// The helper reads the per-object status word through `0x8006DB30`, asks
/// `0x800D9940` whether the object at `+0x50` is still inside its trigger, and
/// raises the `0x8000` bit once. When the object kind returned by
/// `0x80070720` is `0x0C`, the effect record `Wm_en_spsmoke` is spawned at the
/// owner's `+0xAC`/`+0xB0` position.
///
/// # Original
/// - Ghidra: `FUN_80072bc0` at `0x80072BC0` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072bc0_FUN_80072bc0.c`
/// - observed: the `+0x88` status word, the `0x8000` bit, the
///   `FUN_800d9940(*(param_1 + 0x50), uVar1, 0, 0)` guard, the
///   `sVar3 == 0xc` test and the `FUN_8016c890(s_Wm_en_spsmoke_8030f354, 0,
///   &local_28, 0, 0)` call.
///
/// # Arguments
/// - `this`: actor object; `+0x04` owner pointer, `+0x08` live marker,
///   `+0x50` trigger object, `+0x88` status word.
///
/// # Returns
/// The status word produced by `0x8006DB30` (`0` when `+0x08` is clear).
///
/// # Side effects
/// Sets `+0x88 & 0x8000` and spawns one effect.
///
/// # Safety
/// `this` must be a live actor and the trigger object readable. The two
/// callees are called with the argument lists the export shows.
///
/// # Confidence
/// medium - every guard and store is literal; the callees' argument lists are
/// taken from the export even where it drops the incoming registers.
pub unsafe fn d_bc_check_foot_enm(this: usize) -> u32 {
    let bc = DBc::at(this);
    if bc.unk_8() == 0 {
        return 0;
    }
    let previous = crate::game::layouts::DBc::at(this as usize).unk_88();
    // observed 0x80072BF4: r3 is still `this` (`dBc_c::checkFoot()`).
    let mut status = platform::call1(0x8006_DB30, this as u32);
    let trigger = crate::game::layouts::DBc::at(this as usize).unk_50();
    if trigger != 0 && platform::call4(0x800D_9940, trigger, status, 0, 0) != 0 {
        status |= 0x8000;
        crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x8000);
        let kind = d_bc_get_foot_attr(this);
        let owner = bc.unk_4() as usize;
        if (kind & 0xffff) == 0xc && previous & 0x8000 == 0 && owner != 0 {
            let mut position = crate::platform::GuestLocal::new( [0u32; 3]);
            position[0] = crate::game::layouts::RecDBcCheckFootEnmOwner::at(owner as usize).pos();
            position[1] = crate::game::layouts::RecDBcCheckFootEnmOwner::at(owner as usize).unk_b0();
            position[2] = read_u32(SDA2_BASE - 0x73a4);
            platform::call5(
                0x8016_C890,
                0x8030_F354,
                0,
                position.as_mut_ptr() as u32,
                0,
                0,
            );
        }
    }
    status
}

// ---------------------------------------------------------------------------
// 0x80072CB0
// ---------------------------------------------------------------------------

/// Runs the per-frame object update and mirrors the actor position.
///
/// When the object's `+0x10` sub-record exists, `0x8006FA40` runs the update
/// and the first word behind `+0x14` (a pointer to a position vector) is copied
/// into `+0x4C`.
///
/// # Original
/// - Ghidra: `FUN_80072cb0` at `0x80072CB0` (76 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072cb0_FUN_80072cb0.c`
/// - observed: the `+0x10` null test, `FUN_8006fa40()`, and
///   `*(undefined4 *)(param_1 + 0x4c) = **(undefined4 **)(param_1 + 0x14);`.
///
/// # Arguments
/// - `this`: actor object with the update sub-record at `+0x10` and the
///   position pointer at `+0x14`.
///
/// # Returns
/// The word returned by `0x8006FA40`, or `0` when `+0x10` is null.
///
/// # Side effects
/// Writes `+0x4C`, plus whatever the update writes.
///
/// # Safety
/// The object and its `+0x14` target must be readable.
///
/// # Confidence
/// medium - the guard, the call and the store are literal; `0x8006FA40` is a
/// no-argument call in the export, so its own context is unknown.
pub unsafe fn d_bc_check_wall_enm(this: usize, out: u32) -> u32 {
    if crate::game::layouts::DBc::at(this as usize).unk_10() == 0 {
        return 0;
    }
    // observed: `r3` (this) and `r4` (the `float*`) pass straight through.
    let result = crate::platform::call2(0x8006_FA40, this as u32, out);
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    crate::game::layouts::DBc::at(this as usize).set_unk_4c(f32::from_bits(read_u32(position)));
    result
}

// ---------------------------------------------------------------------------
// 0x800714D0
// ---------------------------------------------------------------------------

/// Finds the grid cell in front of an actor and asks the collision layer
/// whether the actor can stand there.
///
/// The two words at `owner+4`/`owner+8` are the raw x range of the current
/// step; they are converted from 20.12 fixed point and expanded by the scan
/// margin. The helper then probes the cell at `x + low` through
/// `0x80070BA0`/`0x80070BF0`, rounds the hit position down to a 16-unit cell
/// boundary and, when the cell is in the same row, calls `0x800CFEA0` to
/// validate the landing. A positive result also selects the `+0xED` flag and
/// the matching vertical offset.
///
/// # Original
/// - Ghidra: `FUN_800714d0` at `0x800714D0` (716 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800714d0_FUN_800714d0.c`
/// - observed: `ABS(fVar3 - fVar1) <= *(float *)(r2 - 0x73b4)`, the
///   `0x80070ba0`/`0x80070bf0` pair at `x + fVar1`, the `& 0xfff0` rounding,
///   the `cVar7` values `0`, `1` and `0x10`, the two `+0x20`/`+0x10` offsets,
///   the `FUN_800cfea0(out[0], *(r13-0x56c0), stage, param_3)` call and the
///   `+0xED` byte write.
/// - observed: the fixed-point conversions are the `CONCAT44(0x43300000, w ^
///   0x80000000) - 2^52` signed-int form divided by `4096.0f`.
///
/// # Arguments
/// - `this`: actor object; `+0x08` points at the range record, `+0x14` at the
///   position triplet, `+0xBC` holds the probe flags, `+0xED` the landing flag.
/// - `out`: three-word result (x, y, z of the cell).
/// - `param_3`: forwarded to `0x800CFEA0`.
///
/// # Returns
/// `1` when the collision test accepted the cell, otherwise `0`.
///
/// # Side effects
/// Writes `out` and, on a hit, `+0xED`.
///
/// # Safety
/// The range record, the position triplet and `out` must be valid; the
/// collision callee must accept the four arguments shown.
///
/// # Confidence
/// medium - every branch and offset is literal; the meaning of the `cVar7`
/// direction codes is inferred from the `0`/`1`/`0x10` comparisons.
pub unsafe fn d_bc_check_dokan_down(this: usize, out: usize, param_3: u32) -> u32 {
    let m_vec3 = MVec3::at(out);
    let range = DBc::at(this).unk_8() as usize;
    let raw_hi = SBcSensorS::at(range).unk_8();
    let raw_lo = SBcSensorS::at(range).unk_4();
    let (low, high) = if raw_lo < raw_hi {
        (raw_lo as f32 / 4096.0, raw_hi as f32 / 4096.0)
    } else {
        (raw_hi as f32 / 4096.0, raw_lo as f32 / 4096.0)
    };
    if (high - low).abs() > read_f32(W96_F_MIN_SCAN) {
        return 0;
    }
    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let x = MVec3::at(pos).x();
    let y = MVec3::at(pos).y();
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let probe_x = (x + low) as f64;
    let probe = crate::platform::in_frame(0x8007_0BA0, || d_bc_get_unit_type(probe_x, y as f64, layer));
    let direction = crate::platform::in_frame(0x8007_0BF0, || d_bc_get_unit_kind(probe_x, y as f64, layer)) as u8;
    if probe & 0x10000 == 0 {
        return 0;
    }
    let mut cell = ((x + low) as i32 & 0xfff0) as u32;
    if direction == 0 {
        cell = cell.wrapping_add(0x20);
    } else if direction == 1 {
        cell = cell.wrapping_add(0x10);
    } else if direction == 0x10 {
        cell = cell.wrapping_add(0x10);
        if crate::game::layouts::DBc::at(this as usize).unk_bc() & 8 == 0 {
            return 0;
        }
    } else {
        return 0;
    }
    cell &= 0xffff;
    if ((x + high) as i32 & 0xffff) < cell as i32 {
        let drop = if direction == 0x10 { 8.0 } else { 0x10 as f32 };
        let cell_x = cell as f32 - drop;
        let mut cell_y = -((-y as i32) & 0xfff0) as f32;
        m_vec3.set_x(cell_x);
        m_vec3.set_y(cell_y);
        m_vec3.set_z(MVec3::at(pos).z());
        let stage = SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as u32;
        // observed: f2 = the y just stored to `out + 4`.
        let hit = crate::platform::guest_fn!(0x800C_FEA0usize, fn(f64, f64, u32, u32, u32) -> u32)(
            cell_x as f64,
            m_vec3.y() as f64,
            read_u32(SDA_BASE - 0x56C0),
            stage,
            param_3,
        );
        if hit != 0 {
            crate::game::layouts::DBc::at(this as usize).set_unk_ed((direction == 0x10) as u8);
            let offset = if direction == 0x10 {
                read_f32(W33_F_PROBE_STEP_BACK)
            } else {
                read_f32(W96_F_TIER_HIGH)
            };
            cell_y -= offset;
            m_vec3.set_y(cell_y);
            return 1;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80072180
// ---------------------------------------------------------------------------

/// Probes the two cells between a pair of packed fixed-point coordinates.
///
/// The record at `param_2` holds three signed 20.12 words: `+4` and `+8` are
/// the x span, `+0xC` the y coordinate. The helper converts them to floats,
/// builds a short vertical test line `y - 1.0f`/`y + 1.0f` and walks it through
/// `0x8006D120`, accepting only cells whose `0x80070BF0` type byte is `9`.
///
/// # Original
/// - Ghidra: `FUN_80072180` at `0x80072180` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072180_FUN_80072180.c`
/// - observed: the `+4`/`+8`/`+0xC` fixed-point conversions, the `-1.0f`
///   (`r2-0x7418`) and `1.0f` bounds, the `FUN_80070bf0(...) >> 0x10 & 0xff`
///   test against `9`, and the `FUN_8006d120(dVar7, local_48)` retry loop.
///
/// # Arguments
/// - `this`: actor object whose `+0x14` is the position triplet and `+0xEC`
///   the collision layer.
/// - `param_2`: four-word fixed-point record.
///
/// # Returns
/// `1` when the probe line reached the far cell, otherwise `0`.
///
/// # Side effects
/// None outside the callees.
///
/// # Safety
/// Both records must be readable and the probe callees callable.
///
/// # Confidence
/// medium - the arithmetic and both loops are literal; the exact geometric
/// meaning of the `9` type byte is inferred.
pub unsafe fn d_bc_check_pole(this: usize, param_2: usize) -> u32 {
    let bc_sensor = SBcSensorS::at(param_2);
    let a = bc_sensor.unk_4();
    let b = bc_sensor.unk_8();
    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let far = a.max(b);
    let probe_y = MVec2::at(pos).y() + far as f32 / 4096.0;
    let centre_y = bc_sensor.unk_c() as f32 / 4096.0;
    let mut sample = crate::platform::GuestLocal::new( [0f32; 2]);
    sample[0] = MVec2::at(pos).x() - (1.0 + centre_y);
    let far_x = MVec2::at(pos).x() + centre_y;
    loop {
        let kind = crate::platform::in_frame(0x8007_0BF0, || d_bc_get_unit_kind(sample[0] as f64, probe_y as f64, crate::game::layouts::DBc::at(this as usize).unk_ec() as u32));
        if (kind >> 16) & 0xff != 9 {
            return 0;
        }
        if call1_f64_ptr(0x8006_D120, far_x as f64, sample.as_mut_ptr() as u32) != 0 {
            return 1;
        }
    }
}

// ---------------------------------------------------------------------------
// 0x80071060
// ---------------------------------------------------------------------------

/// Probes the two grid ends of one direction and reports the touched bits.
///
/// The two column words at `record+4`/`record+8` are converted, ordered and
/// offset by the record's `+0xC` word; the walk then steps along the grid until
/// [`W101_GRID_MARCH`] accepts the position, setting `1 << direction` for the
/// first probe and `0x10 << direction` when both probes hit.
///
/// # Original
/// - Ghidra: `FUN_80071060` at `0x80071060` (428 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80071060_FUN_80071060.c`
/// - observed: the `(int)uVar9 < (int)uStack_44` swap, the
///   `CONCAT44(0x43300000,...) - *(double *)(r2-0x7438)` divisions, the
///   `iVar8 == 1` branch on `-record+0xC` versus `record+0xC - 0x1000`, the
///   `FUN_80070b10`/`FUN_8006d120` loop and `FUN_802dcdc0(uVar9);`.
/// - observed: the two GQR0 prologue blocks only write dead locals, so they
///   carry no data into the body.
/// - Removed: the modelled `_restgpr_27` epilogue call (`0x802DCDC0`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: actor record; `+0x10` points at the grid record, `+0x14` is the
///   three-float position, `+0xEC` the area byte.
/// - `direction`: `0` or `1`.
///
/// # Returns
/// The accumulated bit word (`1 << direction`, `0x10 << direction`).
///
/// # Side effects
/// None beyond the two probes.
///
/// # Safety
/// The grid and position records must be readable and the two probes must
/// accept `(f64, f64, byte)`.
///
/// # Confidence
/// medium - every conversion, branch and bit is literal; the word-to-double
/// idiom is reproduced bit for bit by [`w101_scaled`].
pub unsafe fn d_bc_check_bg_mame_block_plr(this: usize, direction: u32) -> u32 {
    let record = crate::game::layouts::DBc::at(this as usize).unk_10() as usize;
    let high = crate::game::layouts::RecDBcCheckBgMameBlockPlrRecord::at(record as usize).unk_8();
    let low = crate::game::layouts::RecDBcCheckBgMameBlockPlrRecord::at(record as usize).unk_4();
    let (near, far) = if (low as i32) < (high as i32) {
        (w101_scaled(low), w101_scaled(high))
    } else {
        (w101_scaled(high), w101_scaled(low))
    };
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let end = if direction == 1 {
        w101_scaled((SBcSensorS::at(record).unk_c().wrapping_neg()) as u32)
    } else {
        w101_scaled((SBcSensorS::at(record).unk_c() as u32).wrapping_sub(0x1000))
    };
    let mut hit = true;
    let mut bits = 0u32;
    let mut height = crate::platform::GuestLocal::new( MVec2::at(position).y() + near);
    let x = MVec2::at(position).x() + end;
    let step = MVec2::at(position).y() + far;
    loop {
        let probe = call_f64_f64_u32(W101_PROBE_GRID, x as f64, *height as f64, crate::game::layouts::DBc::at(this as usize).unk_ec() as u32);
        if probe == 0 {
            hit = false;
        } else {
            bits |= 1 << direction;
        }
        if call1_f64_ptr(W101_GRID_MARCH, step as f64, (height.as_mut_ptr() as *mut f32) as u32) != 0 {
            break;
        }
    }
    if hit {
        bits |= 0x10 << direction;
    }
    bits
}

// ---------------------------------------------------------------------------
// 0x800717A0
// ---------------------------------------------------------------------------

/// Tests one tile column pair and snaps the position onto the found cell.
///
/// The two record columns are converted and ordered; when they are within the
/// `r2-0x73B4` tolerance the first column is probed with
/// [`W101_CELL_PROBE`]. A `0x10000` result means a cell was found; its kind
/// byte then selects the snap offset (`0x20` for `2`, `0x10` for `3`/`0x12`,
/// with `0x12` also requiring bit `8` of `+0xBC`). The snapped x/y are stored
/// in the caller's float block and the area probe [`W101_AREA_STORE`] decides
/// the return value.
///
/// # Original
/// - Ghidra: `FUN_800717a0` at `0x800717A0` (696 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800717a0_FUN_800717a0.c`
/// - observed: the `ABS((float)(dVar11 - (double)fVar1)) <= *(float *)(r2-0x73b4)`
///   test, the `uVar5 & 0x10000` test, the `cVar6 == '\x02'`/`'\x03'`/`'\x12'`
///   ladder, the three `*pfVar7` stores and the `FUN_800cfea0` call.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: actor record; `+0xC` points at the grid record, `+0x14` at the
///   three-float position, `+0xEC` the area byte.
/// - `out`: three-float destination block.
/// - `param_3`: forwarded to the area probe.
///
/// # Returns
/// `1` when the area probe accepted the snapped position, `0` otherwise.
///
/// # Side effects
/// Writes `out[0..3]` and `this+0xED`.
///
/// # Safety
/// Both records must be live and `out` must provide 12 bytes.
///
/// # Confidence
/// medium - the tolerance, the kind ladder and the stores are literal; the
/// `goto LAB_80071a38` early exits are folded into the `result` variable.
pub unsafe fn d_bc_check_dokan_up(this: usize, out: usize, param_3: u32) -> u32 {
    let m_vec3 = MVec3::at(out);
    let record = crate::game::layouts::DBc::at(this as usize).unk_c() as usize;
    let high = crate::game::layouts::RecDBcCheckDokanUpRecord::at(record as usize).unk_8();
    let low = crate::game::layouts::RecDBcCheckDokanUpRecord::at(record as usize).unk_4();
    let (near, far) = if (low as i32) < (high as i32) {
        (w101_scaled(low), w101_scaled(high))
    } else {
        (w101_scaled(high), w101_scaled(low))
    };
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let mut result = 0u32;
    if (far - near).abs() > read_f32(W101_F_73B4) {
        return result;
    }
    // observed 0x80071888 `fadds f4,f2,f3` then 0x80071898 `fctiwz`: the sum is
    // rounded to single; and 0x800718B4/0x800718B8 add y+scaled first, then 1.0.
    let mut cell_x = (MVec3::at(position).x() + near) as i32 as u32;
    let mut cell_y = (-(read_f32(W101_F_7418)
        + (MVec3::at(position).y()
            + w101_scaled(crate::game::layouts::RecDBcCheckDokanUpRecord::at(record as usize).unk_c())))) as i32 as u32;
    let probe = platform::call3(
        W101_CELL_PROBE,
        cell_x & 0xffff,
        cell_y & 0xffff,
        crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
    );
    if probe & 0x10000 != 0 {
        let kind = platform::call3(
            W101_CELL_KIND,
            cell_x & 0xffff,
            cell_y & 0xffff,
            crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
        ) as u32 & 0xff;
        cell_x &= 0xfff0;
        let mut proceed = true;
        if kind == 2 {
            cell_x += 0x20;
        } else if kind == 3 {
            cell_x += 0x10;
        } else if kind == 0x12 {
            cell_x += 0x10;
            if crate::game::layouts::DBc::at(this as usize).unk_bc() & 8 == 0 {
                proceed = false;
            }
        } else {
            proceed = false;
        }
        if proceed {
            cell_x &= 0xffff;
            let probed_x = ((MVec3::at(position).x() + far) as i32 as u32) & 0xffff;
            if probed_x < cell_x {
                let snapped_x = if kind == 0x12 {
                    w101_bias(cell_x.wrapping_sub(8))
                } else {
                    w101_bias(cell_x.wrapping_sub(0x10))
                };
                m_vec3.set_x(snapped_x as f32);
                m_vec3.set_y(w101_bias((cell_y & 0xfff0).wrapping_neg()) as f32);
                m_vec3.set_z(MVec3::at(position).z());
                // observed: f2 = the y just stored to `out + 4`.
                if crate::platform::guest_fn!(W101_AREA_STORE, fn(f64, f64, u32, u32, u32) -> u32)(
                    m_vec3.x() as f64,
                    m_vec3.y() as f64,
                    read_u32(W93_G_MESSAGE_RECORD),
                    SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as u32,
                    param_3,
                ) != 0
                {
                    if kind == 0x12 {
                        crate::game::layouts::DBc::at(this as usize).set_unk_ed(1);
                    } else {
                        crate::game::layouts::DBc::at(this as usize).set_unk_ed(0);
                        m_vec3.set_y(m_vec3.y() - read_f32(W101_F_7428));
                    }
                    result = 1;
                }
            }
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800768D0
// ---------------------------------------------------------------------------

/// Sweeps a line through the grid and flags every actor it crosses.
///
/// The two endpoints are marched onto the grid through [`W101_GRID_STEP`] and
/// [`W101_GRID_MARCH`]. When they differ on both axes a four-quad block is
/// built, otherwise a single two-point block. Every scroll-layer entry that
/// matches the area mask, the `+0xDE` area byte, `+0xD4 == 0` and a non-zero
/// first word is then tested with [`W101_SEGMENT_TEST`]; a hit sets bit `4` of
/// `+0xD8` and invokes the entry's `+0x40` method.
///
/// # Original
/// - Ghidra: `FUN_800768d0` at `0x800768D0` (736 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800768d0_FUN_800768d0.c`
/// - observed: the two `FUN_8006d120` do-while loops, the `bVar1` "both axes
///   differ" test, the `pfVar8` twelve-float copy loop, `piVar9[0x35] == 0`,
///   `piVar9[0x34] & 0x20`, `piVar9[0x36] = piVar9[0x36] | 4` and the
///   `(*(code *)piVar9[0x10])(*piVar9, *(undefined4 *)(iVar5 + 4))` call.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: actor owner; `+0xEC` area byte, `+0xE5` mask byte, `+4` the
///   object passed to the entry method.
/// - `from`: two-float current point.
/// - `to`: two-float target point.
///
/// # Side effects
/// Marches `from` onto the grid, writes the entry flags and calls the entry
/// method.
///
/// # Safety
/// The scroll-layer list, the grid functions and the entry method pointers
/// must be valid; `from` must provide 8 bytes.
///
/// # Confidence
/// medium - the march loops, the twelve-float block order and the flag stores
/// are literal; the overlapping stack block is reconstructed as one 12-float
/// quad and one 24-float destination.
pub unsafe fn d_bc_check_bomb_break(this: usize, from: usize, to: usize) {
    let m_vec2 = MVec2::at(from);
    let m_vec2_view = MVec2::at(to);
    let mut point_x = crate::platform::GuestLocal::new( m_vec2.x());
    loop {
        // observed 0x800768F0/0x8007693C: every row restarts the x march at
        // `from[0]`; the y cursor keeps advancing from `from[4]`.
        *point_x = m_vec2.x();
        loop {
            call_f64x2_u32x5(
                W101_GRID_STEP,
                *point_x as f64,
                m_vec2.y() as f64,
                0x900_0000,
                2,
                crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
                0xffff_ffff,
                3,
            );
            let reached = call1_f64_ptr(
                W101_GRID_MARCH,
                m_vec2_view.x() as f64,
                (point_x.as_mut_ptr() as *mut f32) as u32,
            );
            if reached != 0 {
                break;
            }
        }
        let reached = call1_f64_ptr(
            W101_GRID_MARCH,
            m_vec2_view.y() as f64,
            (from + MVec2::OFFSET_Y) as u32,
        );
        if reached != 0 {
            break;
        }
    }
    let zero = read_f32(W101_F_7440);
    let mut diagonal = m_vec2.x() != m_vec2_view.x() && m_vec2.y() != m_vec2_view.y();
    let mut quad = [0f32; 12];
    let mut dest = crate::platform::GuestLocal::new( [0f32; 24]);
    if !diagonal {
        // The two points collapse onto one axis, so a single segment is used.
        dest[0] = m_vec2.x();
        dest[1] = m_vec2.y();
        dest[2] = zero;
        dest[3] = m_vec2_view.x();
        dest[4] = m_vec2_view.y();
        dest[5] = zero;
    } else {
        quad[0] = m_vec2.x();
        quad[1] = m_vec2.y();
        quad[2] = zero;
        quad[3] = m_vec2.x();
        quad[4] = m_vec2_view.y();
        quad[5] = zero;
        quad[6] = m_vec2_view.x();
        quad[7] = m_vec2_view.y();
        quad[8] = zero;
        quad[9] = m_vec2_view.x();
        quad[10] = m_vec2.y();
        quad[11] = zero;
        let mut source = 0usize;
        let mut offset = 0usize;
        let mut index = 0i32;
        let mut remaining = 2;
        loop {
            let first = (index + 1) & 3;
            dest[offset] = quad[source];
            dest[offset + 1] = quad[source + 1];
            dest[offset + 2] = quad[source + 2];
            let second = (index + 2) & 3;
            dest[offset + 3] = quad[first as usize * 3];
            index += 2;
            dest[offset + 4] = quad[first as usize * 3 + 1];
            dest[offset + 5] = quad[first as usize * 3 + 2];
            dest[offset + 6] = quad[source + 3];
            dest[offset + 7] = quad[source + 4];
            dest[offset + 8] = quad[source + 5];
            dest[offset + 9] = quad[second as usize * 3];
            dest[offset + 10] = quad[second as usize * 3 + 1];
            dest[offset + 11] = quad[second as usize * 3 + 2];
            offset += 12;
            source += 6;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let mut entry = read_u32(W33_G_SCROLL_HEAD) as usize;
    loop {
        if entry == 0 {
            return;
        }
        if crate::game::layouts::DBc::at(this as usize).unk_e5() & DBgCtr::at(entry).unk_dd() != 0
            && crate::game::layouts::DBc::at(this as usize).unk_ec() == DBgCtr::at(entry).unk_de()
            && DBgCtr::at(entry).blocker() == 0
            && DBgCtr::at(entry).owner() != 0
        {
            let mut hit = false;
            if diagonal {
                let mut block = dest.as_mut_ptr() as u32;
                let mut count = 0;
                while count < 4 {
                    if platform::call4(W101_SEGMENT_TEST, entry as u32, block, 0, 0) != 0 {
                        hit = true;
                        break;
                    }
                    count += 1;
                    block = block.wrapping_add(0x18);
                }
            } else if platform::call4(
                W101_SEGMENT_TEST,
                entry as u32,
                dest.as_mut_ptr() as u32,
                0,
                0,
            ) != 0
            {
                hit = true;
            }
            if hit && DBgCtr::at(entry).flags() & 0x20 != 0 {
                DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 4);
                let method = DBgCtr::at(entry).contact_callback_0() as usize;
                if method != 0 {
                    let call = crate::platform::guest_fn!(method, fn(u32, u32));
                    call(DBgCtr::at(entry).owner(), DBc::at(this).unk_4());
                }
            }
        }
        entry = DBgCtr::at(entry).next() as usize;
    }
}

// ---------------------------------------------------------------------------
// 0x80071DC0
// ---------------------------------------------------------------------------

/// Probes the six-point ground block around the actor and publishes the
/// touched sides.
///
/// The grid record at `+0x10` supplies three column words; they are converted
/// and arranged into six points (three forward, three backward) around the
/// actor's `+0x14` position. Each point is probed with
/// [`W101_PROBE_CELL`]/[`W101_PROBE_KIND`], and a `0x400` reply sets the
/// point's mask word, the `+0xCC` state and, through the mask, the returned
/// bit word. The walk then re-tests every scroll-layer entry with
/// [`W101_POINT_TEST`] and, when `+0xBC` bit `0` is set, snaps the position or
/// clamps it to the last touched actor.
///
/// # Original
/// - Ghidra: `FUN_80071dc0` at `0x80071DC0` (960 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80071dc0_FUN_80071dc0.c`
/// - observed: the `iVar11 < 6` probe loop with `puVar10 = &DAT_802ef610`,
///   `uVar6 & 0x400`, the `piVar13[0x33] - 8U < 2` filter, the
///   `(uVar5 & 0x3f) == 0x3f` early break, the `+0xBC & 1` block and the
///   closing `*(undefined4 *)(iVar4 + 0xd4)`/`+0xd0` stores.
/// - observed: the GQR0 prologue only writes dead locals.
/// - Removed: the two modelled `_restgpr_21` epilogue calls (`0x802DCDA8`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: actor; `+4` model, `+0x14` position, `+0xCC` state, `+0xEC` area
///   byte.
/// - `record`: the caller's grid record block; the listing reads its `+4`/`+8`
///   words from the incoming `r4` and never loads `this+0x10`.
///
/// # Returns
/// The accumulated six-bit mask.
///
/// # Side effects
/// Writes `this+0xCC`, `this+0x34`, `this+0x38`, `this+0xD0` and `+0xD4`.
///
/// # Safety
/// The grid record, position and list entries must be live.
///
/// # Confidence
/// medium - all nineteen block stores, the six probes and the mask tests are
/// literal; the 18 overlapping stack floats are reconstructed as six points.
pub unsafe fn d_bc_check_vine(this: usize, record: usize) -> u32 {
    let mut result = 0u32;
    let model = DBc::at(this).unk_4() as usize;
    if model == 0 {
        return result;
    }
    // observed 0x80071E08 `lwz r0,0x8(r4)` / 0x80071E0C `lwz r5,0x4(r4)`: the
    // grid words come from the incoming r4; the body read `this+0x10`.
    let high = crate::game::layouts::RecDBcCheckVineRecord::at(record as usize).unk_8();
    let low = crate::game::layouts::RecDBcCheckVineRecord::at(record as usize).unk_4();
    let near = if (low as i32) < (high as i32) {
        w101_scaled(high)
    } else {
        w101_scaled(low)
    };
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let base_y = crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).unk_4() as f64;
    let base_x = read_f32(position) as f64;
    let zero = read_f32(W101_F_7440);
    let step_x = w101_scaled(crate::game::layouts::RecDBcCheckVineRecord::at(record as usize).unk_c());
    let mut points = crate::platform::GuestLocal::new( [0f32; 18]);
    points[1] = (base_y + near as f64) as f32;
    points[2] = zero;
    points[5] = zero;
    points[0] = (base_x + step_x as f64) as f32;
    points[4] = (read_f32(W101_F_7418) as f64 + base_y) as f32;
    points[7] = points[1];
    points[6] = (base_x - (read_f32(W101_F_7418) as f64 + step_x as f64) as f32 as f64) as f32;
    points[13] = (read_f32(W101_F_73AC) as f64 + points[1] as f64) as f32;
    points[3] = points[0];
    points[8] = zero;
    points[9] = points[6];
    points[10] = points[4];
    points[11] = zero;
    points[12] = points[0];
    points[14] = zero;
    points[15] = points[6];
    points[16] = points[13];
    points[17] = zero;
    crate::game::layouts::DBc::at(this as usize).set_unk_cc(0);
    let mut index = 0usize;
    while index < 6 {
        let mask_word = crate::game::layouts::GlbW101DatAt802ef610::at(W101_DAT_802EF610 as usize).unk_0(index);
        let probe = call_f64_f64_u32(
            W101_PROBE_CELL,
            points[index * 3] as f64,
            points[index * 3 + 1] as f64,
            DActor::at(model).layer() as u32,
        );
        // observed 0x80071F40 `rlwinm r3,r3,0,24,31`: the kind is a byte.
        let kind = (call_f64_f64_u32(
            W101_PROBE_KIND,
            points[index * 3] as f64,
            points[index * 3 + 1] as f64,
            DActor::at(model).layer() as u32,
        ) & 0xFF) as i32;
        if probe & 0x400 != 0 {
            result |= mask_word;
            if kind == 1 {
                crate::game::layouts::DBc::at(this as usize).set_unk_cc(1);
            } else if kind > 1 {
                crate::game::layouts::DBc::at(this as usize).set_unk_cc(2);
            }
        }
        index += 1;
    }
    let mut touched = 0usize;
    let mut was_touched = false;
    let mut entry = read_u32(W33_G_SCROLL_HEAD) as usize;
    while entry != 0 {
        if crate::game::layouts::DBc::at(this as usize).unk_e5() & DBgCtr::at(entry).unk_dd() != 0
            && read_u8(crate::game::layouts::DBc::at(this as usize).unk_e8() as usize) == DBgCtr::at(entry).unk_de()
            && DBgCtr::at(entry).blocker() == 0
            && (DBgCtr::at(entry).mode() as u32).wrapping_sub(8) < 2
        {
            let mut slot = 0usize;
            while slot < 6 {
                let mask_word = crate::game::layouts::GlbW101DatAt802ef610::at(W101_DAT_802EF610 as usize).unk_0(slot);
                if result & mask_word == 0
                    && call_f64_u32_u32(
                        W101_POINT_TEST,
                        zero as f64,
                        entry as u32,
                        points.as_mut_ptr().add(slot * 3) as u32,
                    ) != 0
                    && DBgCtr::at(entry).owner() != 0
                {
                    result |= mask_word;
                    if DBgCtr::at(entry).mode() == 8 {
                        crate::game::layouts::DBc::at(this as usize).set_unk_cc(2);
                    } else {
                        crate::game::layouts::DBc::at(this as usize).set_unk_cc(0);
                    }
                    was_touched = true;
                    touched = entry;
                }
                slot += 1;
            }
        }
        if result & 0x3f == 0x3f {
            break;
        }
        entry = DBgCtr::at(entry).next() as usize;
    }
    if crate::game::layouts::DBc::at(this as usize).unk_bc() & 1 != 0 && result != 0 {
        if result & 3 == 0 {
            if was_touched {
                if crate::game::layouts::DBc::at(this as usize).unk_d4() < crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).unk_4() {
                    crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).set_unk_4( crate::game::layouts::DBc::at(this as usize).unk_d4());
                }
            } else {
                let snap = ((points[1] as i32) as u32 & 0xfff0) as u16 as i16 as u32;
                // observed 0x800720B8 `fsubs f0,f0,f31` then 0x800720BC
                // `fctiwz`: the near subtraction is single-precision.
                let offset = (w101_bias(snap) as f32 - near) as i32;
                let low_word = (offset as u16) as i16 as u32;
                crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).set_unk_4( w101_bias(low_word) as f32);
            }
        }
        if touched != 0 && DActor::at(model).kind() == 1 {
            platform::call2(W101_TOUCH_ACTOR, touched as u32, this as u32);
            crate::game::layouts::DBc::at(this as usize).set_unk_34(read_f32(position) - DBgCtr::at(touched).center().x());
            crate::game::layouts::DBc::at(this as usize).set_unk_38(crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).unk_4() - DBgCtr::at(touched).center().y());
        }
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_d4(f32::from_bits(crate::game::layouts::RecDBcCheckVinePosition::at(position as usize).unk_4_u32()));
    crate::game::layouts::DBc::at(this as usize).set_unk_d0(touched as u32);
    result
}

// ---------------------------------------------------------------------------
// 0x80072440
// ---------------------------------------------------------------------------

/// Walks the slope between two points and reports the first blocked step.
///
/// The current and target points are snapped through [`scroll_layer_sweep_snap_first_hit_to_grid`]; when the
/// snap lands exactly on the target the walk stops immediately. Otherwise the
/// slope step `abs((to.y - from.y) / (to.x - from.x))` is derived, the camera
/// height supplies the first sample, and the loop advances the x coordinate
/// with [`W101_ADVANCE`] until it reaches the target. Each new grid cell calls
/// [`W101_PROBE_ROOT`] (`0` = blocked) and, for result `2`, the
/// [`W101_PROBE_CELL`]/[`W101_PROBE_KIND`] pair (`0x819` mask).
///
/// # Original
/// - Ghidra: `FUN_80072440` at `0x80072440` (836 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80072440_FUN_80072440.c`
/// - observed: the `FUN_800722c0(iVar6,&local_88)` snap, the
///   `ABS((float)((double)local_a0 - dVar17) / (float)(dVar16 - (double)local_98))`
///   slope, the `>> 3` / `>> 4` cell compares, the
///   `thunk_FUN_8015f480(dVar16, r2-0x7418, &local_a8)` step and the three
///   `*param_4 = ...` writers.
/// - observed: the GQR0 prologue only writes dead locals.
/// - Removed: the four modelled `_restgpr_24` epilogue calls (`0x802DCDB4`).
///   it only restores registers.
///
/// # Arguments
/// - `this`: actor; `+0xEC` area byte.
/// - `from`: two-float current point.
/// - `to`: two-float target point.
/// - `out`: optional one-float result block (blocked x); `0` means none.
///
/// # Returns
/// `1` when a blocking cell or the target was reached, `0` when the walk
/// ended without a result.
///
/// # Side effects
/// May write `*out`, and runs the tile probes.
///
/// # Safety
/// Both point blocks must provide 8 readable bytes and `out` (when non-zero)
/// 4 writable bytes.
///
/// # Confidence
/// medium - the slope, cell compares, probes and three result writers are
/// literal; the camera height is read as the `0x800789A0` result, as in the
/// sibling wave-96 bodies.
pub unsafe fn d_bc_check_wall_player(this: usize, from: usize, to: usize, out: usize) -> u32 {
    let m_vec2 = MVec2::at(from);
    let m_vec2_view = MVec2::at(to);
    let zero = read_f32(W101_F_7440);
    let from_x = m_vec2.x();
    let from_y = m_vec2.y();
    let to_x = m_vec2_view.x();
    let mut fallback = zero as f64;
    let mut hit = false;
    let mut snapped = crate::platform::GuestLocal::at_frame(
        0x28,
        [from_x, from_y, zero, to_x, m_vec2_view.y(), zero],
    );
    if platform::call2(0x8007_22C0, this as u32, snapped.as_mut_ptr() as u32) != 0 {
        hit = true;
        fallback = snapped[3] as f64;
        if from_x == snapped[3] && from_y == snapped[4] && zero == snapped[5] {
            if out != 0 {
                write_f32(out, snapped[3]);
            }
            return 1;
        }
    }
    let target_x = snapped[3];
    let mut slope_y = from_y as f64;
    let mut sample = crate::platform::GuestLocal::at_frame(0x8, from_x);
    let slope = ((snapped[4] - from_y) / (target_x - from_x)).abs() as f64;
    let camera = read_u32(G_CAMERA_OWNER) as usize;
    let mut cell_x = call1_f32(W101_CAMERA_X, camera as u32) as i32;
    let mut last_x = DBg::at(camera).area_bottom() as i32;
    // observed 0x800725A0/0x800725AC: r30 (compared with `sample >> 4`) starts at
    // the camera int (`cell_x`), r29 (compared with `slope_y >> 4`) at the scene
    // word (`last_x`).
    let mut coarse_x = cell_x;
    let mut fine_x = last_x;
    while *sample as f64 != target_x as f64 {
        call_f64x2_ptr(
            W101_ADVANCE,
            target_x as f64,
            read_f32(W101_F_7418) as f64,
            (sample.as_mut_ptr() as *mut f32) as u32,
        );
        if (cell_x as i16) != (*sample as i32 as i16) >> 3
            || (last_x as i16) != (slope_y as i32 as i16) >> 3
        {
            cell_x = ((*sample as i32 as i16) >> 3) as i32;
            last_x = ((slope_y as i32 as i16) >> 3) as i32;
            let probe = call_f64_f64_u32(
                W101_PROBE_ROOT,
                *sample as f64,
                slope_y,
                crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
            );
            if probe == 0 {
                if out != 0 {
                    write_f32(out, *sample);
                }
                return 1;
            }
            if probe == 2
                && ((coarse_x as i16) != (*sample as i32 as i16) >> 4
                    || (fine_x as i16) != (slope_y as i32 as i16) >> 4)
            {
                coarse_x = ((*sample as i32 as i16) >> 4) as i32;
                fine_x = ((slope_y as i32 as i16) >> 4) as i32;
                let mask = call_f64_f64_u32(
                    W101_PROBE_CELL,
                    *sample as f64,
                    slope_y,
                    crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
                );
                call_f64_f64_u32(
                    W101_PROBE_KIND,
                    *sample as f64,
                    slope_y,
                    crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
                );
                if mask & 0x819 != 0 {
                    if out != 0 {
                        write_f32(out, *sample);
                    }
                    return 1;
                }
            }
        }
        slope_y = (slope_y as f32 + slope as f32) as f64;
    }
    let result = if hit {
        if out != 0 {
            write_f32(out, fallback as f32);
        }
        1
    } else {
        0
    };
    result
}

// ---------------------------------------------------------------------------
// 0x80070530
// ---------------------------------------------------------------------------

/// Chooses between the actor's two stored tags by comparing a height.
///
/// The `+0x99` tag is returned when it is set, the player exists, and the
/// incoming height is above the player's `+0xB0` ceiling; otherwise the `+0x98`
/// tag is returned.
///
/// # Original
/// - Ghidra: `FUN_80070530` at `0x80070530` (120 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070530_FUN_80070530.c`
/// - observed: `if ((*(char *)(param_2 + 0x99) == -1) || (iVar2 = FUN_8005f900(), iVar2 == 0))
///   || (param_1 <= (double)*(float *)(iVar2 + 0xb0))` guarding the `+0x98`
///   assignment, with the `+0x99` assignment in the `else`.
/// - observed: the two `ldexpf` calls at `0x80070560`/`0x80070580` write
///   nothing back: the GQR0 branches are dead in this export.
///
/// # Arguments
/// - `param_1`: height to compare against the player ceiling.
/// - `param_2`: actor record; tags at `+0x98`/`+0x99`.
///
/// # Returns
/// The selected tag, sign-extended from `char`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `param_2+0x98..+0x9A` must be readable and the player object (when
/// `0x8005F900` returns one) must be live at `+0xB0`.
///
/// # Confidence
/// medium - the branch, both tag loads and the ceiling compare are literal;
/// the index argument of `0x8005F900` is not printed by the export.
pub unsafe fn d_bc_get_plr_no(param_1: f64, param_2: usize) -> i32 {
    let bc = DBc::at(param_2);
    let mut result = bc.unk_98() as i8;
    let alternate = bc.unk_99() as i8;
    if alternate != -1 {
        // observed 0x80070554..0x80070560: passes `extsb(alternate)` in r3 to 0x8005f900.
        let player = platform::call1(W101_PLAYER_AT, alternate as i32 as u32) as usize;
        if player != 0 && param_1 > DBaseActor::at(player).pos().y() as f64 {
            result = alternate;
        }
    }
    result as i32
}

// ---------------------------------------------------------------------------
// 0x800709C0
// ---------------------------------------------------------------------------

/// Runs the tile scan unless the result mask is already set.
///
/// # Original
/// - Ghidra: `FUN_800709c0` at `0x800709C0` (128 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800709c0_FUN_800709c0.c`
/// - observed: `uVar1 = FUN_80070ba0();` then
///   `if ((param_5 & uVar1) == 0) uVar2 = FUN_80076630(param_1,param_2,param_4,param_3);`
///   and the `else` arm returning `1`.
///
/// # Arguments
/// - `param_1`, `param_2`: the point handed to the tile scan (`f64`).
/// - `param_3`: area word (third argument of `0x80076630`).
/// - `param_4`: filter byte (third argument of `0x80070BA0`).
/// - `param_5`: result mask tested against the probe.
///
/// # Returns
/// `1` when the probe already matched, otherwise the scan result.
///
/// # Side effects
/// Whatever `0x80070BA0`/`0x80076630` do to the scroll-layer list.
///
/// # Safety
/// The probe and scan must accept the shown arguments.
///
/// # Confidence
/// medium - the mask test, the argument swap `(param_4, param_3)` and the `1`
/// arm are literal; the probe's own argument list is inferred from
/// `0x80070BA0`'s export and the `0x8011C8B0` call site.
pub unsafe fn d_bc_check_bg(
    param_1: f64,
    param_2: f64,
    param_3: u32,
    param_4: u8,
    param_5: u32,
) -> u32 {
    // The probe is called with the entry registers untouched: `r3 = param_3`
    // and `r4 = param_4` (0x80070BA0 only reads `r3`, which it forwards as the
    // layer word). The scan below is the one with the swapped pair.
    let mask = call_f64_f64_u32(W101_PROBE_CELL, param_1, param_2, param_3);
    if param_5 & mask == 0 {
        call_f64_f64_u32_u32(W101_TILE_SCAN, param_1, param_2, param_4 as u32, param_3)
    } else {
        1
    }
}

// ---------------------------------------------------------------------------
// 0x80070EF0
// ---------------------------------------------------------------------------

/// Publishes both directions of the actor's ground state into `+0x88`.
///
/// The two directions are probed by [`W101_PROBE_DIR`] (with `uVar4` and its
/// inverse), the results are combined into a two-bit state, and the state
/// drives the `0x400` "blocked" flag, a small forward step on the caller's
/// `+0xAC`, two word-table tests at `r13-0x73C8`/`-0x73C0`, and two
/// [`W101_PROBE_DIR`] calls that add their flags to `+0x88`.
///
/// # Original
/// - Ghidra: `FUN_80070ef0` at `0x80070EF0` (360 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070ef0_FUN_80070ef0.c`
/// - observed: `uVar4 = (uint)(*(float *)(iVar1 + 0x2c) < *(float *)(r2-0x7440));`,
///   the `FUN_80071060(iVar1,uVar4)` pair, `*(uint *)(iVar1 + 0x88) & 0x400`,
///   the `r13 + -0x73c8/-0x73c0` table words, the `FUN_8006faa0` pair and the
///   final `*(uint *)(iVar1 + 0x88) = ... | uVar2 | uVar3;`.
///
/// # Arguments
/// - `this`: actor record; `+0x2C` height, `+0x88` flags, `+0x8C` table mask,
///   `+0x10` pointer-to-flags.
/// - `state`: state block whose `+0xAC` float receives the step.
///
/// # Returns
/// The combined probe word (also passed to the epilogue). The export prints
/// `FUN_802dcdc0()` without an argument, so the value is inferred from `r3`.
///
/// # Side effects
/// Writes `this+0x88`, `this+0x10`'s target and `state+0xAC`.
///
/// # Safety
/// Both records must be live and `this+0x10` must point at a writable word.
///
/// # Confidence
/// medium - all masks, compares and stores are literal; the return value is
/// inferred because the epilogue argument is not printed.
pub unsafe fn d_bc_check_bg_plr_lr(this: usize, state: usize) -> u32 {
    let base_actor = DBaseActor::at(state);
    let flags_cell = crate::game::layouts::DBc::at(this as usize).unk_10() as usize;
    let mut bits = SBcSensorS::at(flags_cell).unk_0();
    let direction = u32::from(crate::game::layouts::DBc::at(this as usize).unk_2c() < read_f32(W101_F_7440));
    let forward = platform::call2(W101_PROBE_DIR, this as u32, direction);
    let backward = platform::call2(W101_PROBE_DIR, this as u32, direction ^ 1);
    let mut combined = forward | backward;
    if crate::game::layouts::DBc::at(this as usize).unk_bc() & 8 != 0 {
        combined = (combined >> 4) & 3;
    }
    if combined & 3 == 3 || crate::game::layouts::DBc::at(this as usize).unk_88() & 0x400 != 0 {
        bits |= 0x8000_0000;
        base_actor.pos().set_x(base_actor.pos().x() + read_f32(W101_F_7418));
    }
    if combined & 3 == 3 {
        crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | 0x400);
    } else if combined == 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() & 0xffff_fbff);
    }
    let mut candidate = bits;
    // 0x80070FBC: both word tables are r2-relative (r2-0x73C8 / r2-0x73C0).
    if crate::game::layouts::DBc::at(this as usize).unk_8c() & read_u32(SDA2_BASE - 0x73c8 + direction as usize * 4) != 0
        && crate::game::layouts::DBc::at(this as usize).unk_8c() & read_u32(SDA2_BASE - 0x73c0 + direction as usize * 4) == 0
    {
        candidate = bits | 0x8000_0000;
    }
    let first = platform::call3(W101_STATE_STEP, this as u32, direction, candidate);
    if first & 0x3f != 0 && first & 0xc0 == 0 {
        bits |= 0x8000_0000;
    }
    SBcSensorS::at(flags_cell).set_unk_0(SBcSensorS::at(flags_cell).unk_0() & 0xfdff_ffff);
    let second = platform::call3(W101_STATE_STEP, this as u32, direction ^ 1, bits & 0xfdff_ffff);
    crate::game::layouts::DBc::at(this as usize).set_unk_88(crate::game::layouts::DBc::at(this as usize).unk_88() | first | second);
    // 0x80071034: r3 is first | second when the function returns.
    first | second
}

// ---------------------------------------------------------------------------
// 0x80071210
// ---------------------------------------------------------------------------

/// Advances one actor's slide step and rebuilds its contact flags.
///
/// The body snapshots the status word into `+0x8C`, copies the area byte from
/// the stage object into `+0xEC`, and recomputes the two position deltas
/// `+0x2C`/`+0x30` from the two float vectors at `+0x14`/`+0x18`. The y delta is
/// clamped to `[r2-0x73DC, r2-0x7418]` before the two flag passes
/// ([`d_bc_check_bg_plr_ud`], [`d_bc_check_bg_plr_lr`]) and the side query ([`d_bc_check_ride_again`]).
///
/// When the two flag passes report motion (`0x18000`) and the x position moved,
/// [`d_bc_get_saka_move_angle`] classifies the direction and the y position is nudged along
/// the slope by `sin/cos` of the returned 16-bit angle.
///
/// # Original
/// - Ghidra: `FUN_80071210` at `0x80071210` (408 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80071210_FUN_80071210.c`
/// - observed: `*(param_1 + 0x8c) = *(param_1 + 0x88);`,
///   `*(param_1 + 0xec) = *(param_2 + 0x38f);`, `FUN_8006d440();`, the
///   `+0x2C`/`+0x30` differences, the `fVar6 <= r2-0x7440` /
///   `r2-0x73DC < fVar6` / `fVar6 < r2-0x7418` clamp, the two flag calls, the
///   `& 0x18000` test and the `FUN_80237BD0`/`FUN_80237C40` pair applied to
///   `(x - old_x)` at `+0x34`.
/// - observed: all six GQR0 prologue blocks write dead locals.
///
/// # Arguments
/// - `this`: actor record (`+0x14`/`+0x18` are the two position vectors,
///   `+0x88`/`+0x8C` the status words, `+0xEC` the area byte).
/// - `owner`: stage object; `+0x38F` is the area byte copied into `+0xEC`.
///
/// # Returns
/// The accumulated status/contact flags from the two passes.
///
/// # Side effects
/// Writes `+0x2C`, `+0x30`, `+0x8C`, `+0xEC` and possibly `+0x34` of `this`.
///
/// # Safety
/// `this` and `owner` must be live at the offsets used; the two position
/// pointers must be readable and the first one writable.
///
/// # Confidence
/// medium - the stores, clamp and flag tests are literal; the GQR3 angle scale
/// is assumed to be zero, matching the precedent in [`d_bg_d_bg_get_up_limit_scroll`]'s
/// `r2-0x71F0` conversion.
pub unsafe fn d_bc_check_bg_plr(this: usize, owner: usize) -> u32 {
    crate::game::layouts::DBc::at(this as usize).set_unk_8c(crate::game::layouts::DBc::at(this as usize).unk_88());
    crate::game::layouts::DBc::at(this as usize).set_unk_ec(DActor::at(owner).layer());
    platform::call1(W103_CALL_8006D440, this as u32);
    let zero = read_f32(W91_F_ZERO);
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let previous = crate::game::layouts::DBc::at(this as usize).unk_18() as usize;
    crate::game::layouts::DBc::at(this as usize).set_unk_2c(MVec2::at(position).x() - MVec2::at(previous).x());
    let mut delta_y = MVec2::at(position).y() - MVec2::at(previous).y();
    crate::game::layouts::DBc::at(this as usize).set_unk_30(delta_y);
    if delta_y <= zero {
        if read_f32(W103_F_73DC) < delta_y {
            delta_y = read_f32(W103_F_73DC);
            crate::game::layouts::DBc::at(this as usize).set_unk_30(delta_y);
        }
    } else if delta_y < read_f32(W91_F_ONE) {
        crate::game::layouts::DBc::at(this as usize).set_unk_30(read_f32(W91_F_ONE));
    }
    // The Rust callees run their guest calls one original frame lower, as
    // the original's do (`0x8006CA70` records a stack address deep under
    // `0x80070E70`/`0x80070EF0` into `0x80429D98`).
    let mut flags = platform::in_frame(0x8007_0E70, || d_bc_check_bg_plr_ud(this as u32, owner as u32));
    // 0x800712BC: +0x14 is read again after the first pass.
    let old_x = MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_14() as usize).x();
    flags |= platform::in_frame(0x8007_0EF0, || d_bc_check_bg_plr_lr(this, owner));
    let now_x = MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_14() as usize).x();
    if flags & 0x1_8000 != 0 && now_x != old_x {
        let moved_down = now_x < old_x;
        let angle = platform::in_frame(0x8007_0920, || d_bc_get_saka_move_angle(this as u32, moved_down as u32))
            as u32
            & 0xffff;
        if angle != 0 {
            // 0x80071318: psq_l through GQR3 reads the halfword unsigned.
            let radians = platform::fmuls(read_f32(crate::boot::entry::SDA2_BASE - 0x73B8) as f64, angle as f64);
            let sine = call1_f64(W33_TRIG_B, radians as f64) as f32;
            let cosine = call1_f64(W33_TRIG_A, radians as f64) as f32;
            let current = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
            let dx = platform::fsubs(MVec2::at(current).x() as f64, old_x as f64);
            let rise = platform::fmuls(dx as f64, (sine / cosine) as f64);
            MVec2::at(current).set_y(platform::fadds(MVec2::at(current).y() as f64, rise as f64));
        }
    }
    platform::in_frame(0x8007_13B0, || d_bc_check_ride_again(this, owner as u32, flags));
    flags
}

// ---------------------------------------------------------------------------
// 0x80070130
// ---------------------------------------------------------------------------

/// Runs the per-frame cell walk for one actor position and returns the
/// accumulated step flags.
///
/// The two cell probes ([`d_bc_get_unit_type`], [`d_bc_get_unit_kind`]) classify the point;
/// when either reports something, [`W103_STEP_REJECT`] may reject it. The four
/// `0x8006Dxxx` tests then decide whether the walk continues. On a walkable hit
/// the body nudges the actor's x by up to `0x2000` of a cell (`7` or `0xF`
/// cells wide, depending on [`d_bc_check_hit_mame_block`]) and sets the direction/mode bits
/// (`1`/`2`, `4`/`8`, `0x800`/`0x1000`) before `0x8006D460` stores the
/// per-mode value word.
///
/// # Original
/// - Ghidra: `FUN_80070130` at `0x80070130` (916 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80070130_FUN_80070130.c`
/// - observed: `FUN_802dcd6c` (`__savegprlr_25`) printing the `(r3, r4)` pair,
///   so `iVar6` is the actor and `uVar13` the flags word; `extraout_f1` is the
///   incoming `x` and `param_2` the incoming `y`.
/// - observed: the `uVar7 & 0x819` gate, the `iVar14 = 7` / `0xF` outcomes,
///   `uVar2 = iVar14 * 0x1000`, the `-0x2000` / `0x2000` clamps, the
///   `uVar11 + iVar10` word-to-double conversion, the `0x99` sign-byte compare
///   through [`d_bc_get_plr_no`] and the final `FUN_8006d460` call.
/// - observed: `uVar17 & 0x10000000` and `uVar17 & 0x80000000` are bits of the
///   second word (`r4`), because `uVar17` packs `r3:r4`.
/// - observed: every GQR0 block in the prologue writes dead locals.
///
/// # Arguments
/// - `x`: world x coordinate (`f1`).
/// - `y`: world y coordinate (`f2`).
/// - `actor`: actor record; `+0x14` is the position vector, `+0x2C` the z
///   offset, `+0x99` the last direction byte and `+0xEC` the layer byte.
/// - `flags`: the caller's status word (bits `0x10000000` and `0x80000000` are
///   tested).
/// - `param_5`: mode, `0` or `1`, which selects the direction of the x nudge
///   and the per-mode word at [`W103_MODE_WORDS`].
///
/// # Returns
/// The accumulated flags (`0x100`, `0x200`, `1`/`2`, `4`/`8`, `0x800`/`0x1000`)
/// or `0`.
///
/// # Side effects
/// May rewrite the actor's x, call [`W103_TILE_FLAGS`] and store the mode word.
///
/// # Safety
/// `actor` must be live at the offsets used and its position pointer writable.
///
/// # Confidence
/// medium - every branch, mask and store is literal; the `(uint)` casts of the
/// scaled coordinates are reproduced as 32-bit truncations, and the roles of
/// the five `0x8006Dxxx` callees are named after their use.
pub unsafe fn d_bc_check_wall_0130(x: f64, y: f64, actor: usize, flags: u32, param_5: u32) -> u32 {
    let bc = DBc::at(actor);
    let layer = bc.unk_ec() as u32;
    let mask = crate::platform::in_frame(0x8007_0BA0, || d_bc_get_unit_type(x, y, layer));
    let kind = crate::platform::in_frame(0x8007_0BF0, || d_bc_get_unit_kind(x, y, layer));
    if mask == 0 && kind == 0 {
        return 0;
    }
    if call_f64_f64_u32(W103_STEP_REJECT, x, y, actor as u32) != 0 {
        return 0;
    }
    let zero = read_f32(W91_F_ZERO);
    let mut point = crate::platform::GuestLocal::new( [x as f32, y as f32, zero]);
    let cell = platform::call1(W103_CELL_OPEN, mask);
    if cell != 0 {
        call6(
            W103_CELL_ATTACH,
            actor as u32,
            mask,
            kind,
            flags,
            point.as_mut_ptr() as u32,
            1,
        );
        return 0;
    }
    if platform::call5(
        W103_CELL_PROBE,
        actor as u32,
        mask,
        kind,
        flags,
        point.as_mut_ptr() as u32,
    ) != 0
    {
        return 0;
    }
    if call_f64x2_u32x3(W103_STEP_A, x, y, actor as u32, flags, param_5 & 0xff) != 0 {
        return 0x100;
    }
    let mut result = 0u32;
    if call_f64x2_u32x3(W103_STEP_B, x, y, actor as u32, flags, param_5 & 0xff) != 0 {
        result = 0x200;
    }
    let extra = call_f64x2_u32x3(W103_STEP_C, x, y, actor as u32, flags, param_5 & 0xff);
    if extra != 0 {
        result |= extra;
        if flags & 0x1000_0000 != 0 {
            return 0;
        }
    }
    if mask & 0x819 != 0 {
        let mut width = 0i32;
        let mut walked = false;
        let height = crate::platform::in_frame(0x8007_0A40, || d_bc_check_hit_mame_block(x, y, layer));
        if height == 0 {
            width = 7;
            walked = true;
        } else if height == 2 {
            width = 0xf;
            walked = true;
        }
        if walked {
            let scale = read_f32(W101_F_740C);
            let limit = width * 0x1000;
            let scaled_x = (scale as f64 * x) as i32 as u32;
            let position = bc.unk_14() as usize;
            let mut cell = (scale as f64 * MVec2::at(position).x() as f64) as i32 as u32;
            cell &= 0xffff_f000;
            let mut step;
            if param_5 == 0 {
                step = -((scaled_x & limit as u32) as i32);
                if read_f32(W91_F_ZERO) != bc.unk_2c() {
                    let mut bound = (scale as f64 * -(bc.unk_2c() as f64)) as i32;
                    if -0x2000 < bound {
                        bound = -0x2000;
                    }
                    if step < bound {
                        step = bound;
                    }
                }
                cell = cell.wrapping_add(0xf00);
            } else {
                step = limit - (limit & scaled_x as i32);
                if read_f32(W91_F_ZERO) != bc.unk_2c() {
                    let mut bound = (scale as f64 * -(bc.unk_2c() as f64)) as i32;
                    if bound < 0x2000 {
                        bound = 0x2000;
                    }
                    if bound < step {
                        step = bound;
                    }
                }
            }
            if step != 0 && flags & 0x8000_0000 == 0 {
                let target = bc.unk_14() as usize;
                MVec2::at(target).set_x((w101_bias(cell.wrapping_add(step as u32)) as f32) / read_f32(W101_F_740C));
            }
            let mut value = result;
            if step != 0 {
                value = result | 1;
                if param_5 != 0 {
                    value = result | 2;
                }
            }
            let mut next = value | 4;
            if param_5 != 0 {
                next = value | 8;
            }
            result = next;
            let last = bc.unk_99() as i8;
            if last != -1 {
                let candidate = crate::platform::in_frame(0x8007_0530, || d_bc_get_plr_no(y, actor)) as i8;
                result = next | 0x1000;
                if candidate == last {
                    result = next | 0x800;
                }
            }
            platform::call3(W103_TILE_FLAGS, actor as u32, kind, param_5);
        }
    }
    call_f64x2_u32x2_void(
        W103_STEP_FINISH,
        x,
        y,
        actor as u32,
        read_u32(W103_MODE_WORDS + param_5 as usize * 4),
    );
    result
}

// ---------------------------------------------------------------------------
// 0x80071A60
// ---------------------------------------------------------------------------

/// Places the actor on the nearest grid edge of the cell ahead and returns
/// whether the stage object was found there.
///
/// The record at `[owner+0x10]` holds three grid words: `+4`/`+8` are ordered
/// and turned into two probe coordinates relative to the actor's y, and `+0xC`
/// becomes the x shift (mode `0` adds it, mode `1` subtracts it plus two
/// units). The two probes are classified through [`d_bc_get_unit_kind`] and
/// [`d_bc_get_unit_type`]; the kind pair must match the `0x18`/`0x1A` row selected by
/// the mode. The snapped coordinates are written to `out` (x cleared of its low
/// nibble, y rounded up to the next nibble) and
/// [`stage_object_tile_lookup`] is asked for the stage object at that point.
///
/// # Original
/// - Ghidra: `FUN_80071a60` at `0x80071A60` (860 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80071a60_FUN_80071a60.c`
/// - observed: `FUN_802dcd5c` (`__savegprlr_21`) printing the `(r3, r4)` pair,
///   so `iVar5` is the owner and `pfVar8` the three-float out block;
///   `extraout_f1` is the incoming `x`.
/// - observed: the `+4`/`+8` ordering, `(uint)(short)((ushort)(int)dVar17 &
///   0xfff0)`, `-(int)(short)(((ushort)(int)-local_68[0] & 0xfff0) + 0x10)`,
///   the two `0x43300000` conversions and the final `FUN_800cfea0` call.
/// - observed: `iVar9` is reused as the `0x18`/`0x1A` kind constant after the
///   record pointer is no longer needed; both comparisons are kept.
/// - observed: every GQR0 block in the prologue writes dead locals.
///
/// # Arguments
/// - `x`: actor x (`f1`).
/// - `y`: actor y (`f2`).
/// - `owner`: actor record; `+0x10` is the grid record, `+0x14` the position,
///   `+0xEC` the layer byte, `+0xBC` the flag byte and `+0xED` the result byte.
/// - `out`: three-float destination.
/// - `mode`: `0` or `1`; selects the x shift direction and the kind row.
/// - `object_out`: pointer handed to [`stage_object_tile_lookup`].
///
/// # Returns
/// `1` when the stage object lookup hit, `0` otherwise.
///
/// # Side effects
/// Writes the three floats at `out`, the byte at `+0xED` and the object id
/// through `object_out`.
///
/// # Safety
/// The owner, its grid record and the out buffers must be live.
///
/// # Confidence
/// medium - the ordering, kind tests, nibble arithmetic and calls are literal;
/// the grid record's `+4`/`+8`/`+0xC` word roles are inferred from use.
pub unsafe fn d_bc_check_dokan_lr(
    x: f64,
    y: f64,
    owner: usize,
    out: usize,
    mode: i32,
    object_out: u32,
) -> u32 {
    let bc = DBc::at(owner);
    let m_vec3 = MVec3::at(out);
    let record = bc.unk_10() as usize;
    let position = bc.unk_14() as usize;
    let position_y = MVec3::at(position).y();
    let mut point = [0.0f32; 3];
    point[2] = 176.0;
    let first = crate::game::layouts::RecDBcCheckDokanLrRecord::at(record as usize).unk_4();
    let second = crate::game::layouts::RecDBcCheckDokanLrRecord::at(record as usize).unk_8();
    if (first as i32) < (second as i32) {
        point[0] = (x + (position_y + w103_scaled(first)) as f64) as f32;
        point[1] = (y + (position_y + w103_scaled(second)) as f64) as f32;
    } else {
        point[0] = (x + (position_y + w103_scaled(second)) as f64) as f32;
        point[1] = (y + (position_y + w103_scaled(first)) as f64) as f32;
    }
    let grid = crate::game::layouts::RecDBcCheckDokanLrRecord::at(record as usize).unk_c();
    let shift = if mode == 0 {
        read_f32(W91_F_ONE) + w103_scaled(grid)
    } else {
        -(read_f32(W91_F_ONE) + read_f32(W91_F_ONE) + w103_scaled(grid))
    };
    let (low_kind, middle_kind, target) = if mode == 0 {
        (8u32, 9u32, 0x18u32)
    } else {
        (10u32, 11u32, 0x1au32)
    };
    let probe_x = (MVec3::at(position).x() + shift) as f64;
    let layer = bc.unk_ec() as u32;
    let mut masks = [0u32; 2];
    let mut kinds = [0u32; 2];
    let mut index = 0usize;
    while index < 2 {
        kinds[index] = crate::platform::in_frame(0x8007_0BF0, || d_bc_get_unit_kind(probe_x, point[index] as f64, layer)) & 0xff;
        masks[index] = crate::platform::in_frame(0x8007_0BA0, || d_bc_get_unit_type(probe_x, point[index] as f64, layer));
        index += 1;
    }
    if masks[0] & 0x1_0000 == 0 {
        return 0;
    }
    if kinds[0] == target {
        if bc.unk_bc() & 8 == 0 {
            return 0;
        }
        if kinds[1] != target {
            return 0;
        }
    } else {
        if kinds[0] != middle_kind {
            return 0;
        }
        if kinds[1] != low_kind && kinds[1] != middle_kind {
            return 0;
        }
    }
    let snapped_x = ((((probe_x as i32) as u16) & 0xfff0) as i16 as i32) as u32;
    let negated = (-point[0]) as i32;
    let inner = ((((negated as u32) as u16) & 0xfff0) as i32) + 0x10;
    let snapped_y = (-(inner as i16 as i32)) as u32;
    m_vec3.set_x(w101_bias(snapped_x) as f32);
    m_vec3.set_y(w101_bias(snapped_y) as f32);
    m_vec3.set_z(MVec3::at(position).z());
    let stage = SStageInfoS::at(platform::read_u32(G_STAGE_INFO) as usize).stage_index() as u32;
    let hit = stage_object_tile_lookup(
        w101_bias(snapped_x) as f32 as f64,
        (read_f32(W91_F_ONE) + w101_bias(snapped_y) as f32) as f64,
        read_u32(W103_G_56C0),
        stage,
        object_out as usize,
    );
    if hit == 0 {
        return 0;
    }
    if kinds[0] == target {
        bc.set_unk_ed(1);
        m_vec3.set_x(m_vec3.x() + read_f32(W96_F_STEP_TIER));
    } else {
        bc.set_unk_ed(0);
        if mode == 0 {
            m_vec3.set_x(m_vec3.x() + read_f32(W33_F_PROBE_STEP_BACK));
        }
    }
    1
}

// ---------------------------------------------------------------------------
// 0x80073670
// ---------------------------------------------------------------------------

/// Sweeps every scroll-layer entry around the actor and accumulates the
/// per-entry contact bits.
///
/// The trigger record at `[actor+8]` is decoded through [`d_bc_get_foot_ofs`] into
/// three offsets; the sweep then tests each listed entry with
/// [`W101_ACTOR_FILTER`] and [`scroll_layer_entry_probe_contact_normal`]. A hit builds the entry's two
/// midpoint coordinates plus the bias and either hands them to
/// [`d_bc_get_obj_bg_coin`] (kinds `5..7`) or runs the full attribute ladder against the
/// entry's `+0xD0` mask, setting `+0xD8` bits and the accumulated result. The
/// later part of the sweep runs the player-object query [`d_bc_get_actor`], the
/// two virtual hooks and finally lifts the actor by the step constant.
///
/// # Original
/// - Ghidra: `FUN_80073670` at `0x80073670` (1104 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80073670_FUN_80073670.c`
/// - observed: `FUN_802dcd74` (`__savegprlr_27`) printing the `(r3, r4)` pair
///   (`actor`, `flags`), and `extraout_f1` as the incoming bias.
/// - observed: the `*(r13-0x58a0)` list walk, `FUN_80080e40(puVar14,iVar6,
///   uVar12,3)`, the `FUN_80073290` call, the `puVar14[0x18..0x1d]` midpoints,
///   the `puVar14[0x33] - 5 < 3` split, every `+0xD0` mask test and the
///   `+0xD8` OR stores, `FUN_80070760`, `FUN_80081030`, `FUN_80070600`,
///   `FUN_800731e0`, `FUN_800705b0`, `FUN_80080d00` and the two indirect calls.
/// - observed: the `countLeadingZeros` chain reduces to `kind <= 2`.
/// - observed: `uVar18 & 0x8000000`/`& 0x4000`/`& 0x10000000` are bits of the
///   `r4` flags word; the GQR0 prologue writes dead locals.
///
/// # Arguments
/// - `bias`: the `f1` word added to the x midpoint and forwarded to
///   [`scroll_layer_entry_probe_contact_normal`].
/// - `actor`: dynamic actor; `+8` is the trigger record, `+0x14` the position.
/// - `flags`: caller status word tested throughout the attribute ladder.
///
/// # Returns
/// The accumulated contact bits.
///
/// # Side effects
/// Writes entry `+0xD8` bits, the actor position (x and y) and calls the two
/// virtual hooks.
///
/// # Safety
/// The actor, the scroll-layer list and every listed entry must be live; the
/// function pointers at `+0x60`/`+0x40` must be valid when present.
///
/// # Confidence
/// medium - every mask, store and call is literal; the bit names come from the
/// comments of the already translated tile routines.
pub unsafe fn d_bc_check_obj_foot(bias: f32, actor: usize, flags: u32) -> u32 {
    let bc = DBc::at(actor);
    let mut decoded = crate::platform::GuestLocal::at_frame_unwritten(0x54, [0.0f32; 3]);
    if platform::call2(0x8007_2DB0, actor as u32, decoded.as_mut_ptr() as u32) == 0 {
        return 0;
    }
    let position = bc.unk_14() as usize;
    let pos_x = MVec2::at(position).x();
    let mut pos_y = MVec2::at(position).y();
    let start = [decoded[0] + pos_x, decoded[1] + pos_x, decoded[2] + pos_y];
    let zero = read_f32(W91_F_ZERO);
    let half = read_f32(W103_F_73F4);
    let mut result = 0u32;
    let mut entry = read_u32(W33_G_SCROLL_HEAD) as usize;
    while entry != 0 {
        if call4(W101_ACTOR_FILTER, entry as u32, actor as u32, flags, 3) != 0 {
            let mut point = crate::platform::GuestLocal::at_frame(0x18, start);
            let mut normal = crate::platform::GuestLocal::at_frame_unwritten(0x24, [0.0f32; 3]);
            // 0x8007375C: the original 0x80073290 (the Rust one in
            // src/game/stage.rs does its circle arm in doubles).
            let contact =
                crate::platform::guest_fn!(0x8007_3290, fn(f64, u32, u32, u32, u32) -> u32);
            if contact(
                bias as f64,
                actor as u32,
                entry as u32,
                point.as_mut_ptr() as u32,
                normal.as_mut_ptr() as u32,
            ) != 0
            {
                let mut probe = crate::platform::GuestLocal::at_frame(0x30, [0.0f32; 3]);
                probe[0] = (DBgCtr::at(entry).corner_0().x() + DBgCtr::at(entry).corner_2().x())
                    * half
                    + bias;
                probe[1] =
                    (DBgCtr::at(entry).corner_0().y() + DBgCtr::at(entry).corner_2().y()) * half;
                probe[2] = zero;
                let kind = crate::game::layouts::RecDBcCheckObjFootEntry::at(entry as usize).mode();
                if kind.wrapping_sub(5) < 3 {
                    platform::call4(
                        0x8007_4FF0,
                        actor as u32,
                        entry as u32,
                        probe.as_mut_ptr() as u32,
                        flags,
                    );
                } else {
                    let attr = DBgCtr::at(entry).flags();
                    let mut value;
                    if flags & 0x0800_0000 != 0 && attr & 0x20 != 0 {
                        value = 0x40_0000;
                        DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 4);
                    } else if flags & 0x4000 != 0 && attr & 0x40 != 0 {
                        value = 0x40_0000;
                        DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 2);
                    } else {
                        value = 0x1_0000;
                        if attr & 0x200 != 0 && flags & 0x0010_0000 != 0 {
                            value = 0x81_0000;
                            DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 0x20);
                        }
                        if attr & 0x80 != 0 {
                            if flags & 0x0080_0000 == 0 {
                                if flags & 0x0040_0000 != 0 {
                                    value |= 0x80_0000;
                                    DBgCtr::at(entry)
                                        .set_rev_state(DBgCtr::at(entry).rev_state() | 0x20);
                                }
                            } else {
                                value |= 0x40_0000;
                                DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 8);
                            }
                        }
                        if attr & 0x100 != 0 && flags & 0x00c0_0000 != 0 {
                            value |= 0x40_0000;
                            DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 8);
                        }
                        if platform::call1(0x8007_0760, actor as u32) != 0 {
                            value |= 0x4000;
                        }
                        if flags & 8 != 0 && kind == 10 {
                            DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 0x10);
                        }
                        if flags & 0x1000_0000 != 0 && value & 0x40_0000 != 0 {
                            value &= 0xfffe_ffff;
                        }
                        if platform::call2(W103_ENTRY_TOUCH, entry as u32, flags) != 0 {
                            if attr & 0x40_0000 != 0 {
                                value |= 0x2_0000;
                            }
                            if attr & 4 != 0 {
                                platform::call2(0x8007_0600, actor as u32, 1);
                            }
                            if DBgCtr::at(entry).flags() & 8 != 0 {
                                platform::call2(0x8007_0600, actor as u32, 1);
                                value |= 0x0200_0000;
                            }
                            if DBgCtr::at(entry).flags() & 0x10 != 0 {
                                platform::call2(0x8007_0600, actor as u32, 10);
                            }
                            // 0x80073960: the contact height is the normal's
                            // y (r1+0x28), not its x.
                            let floor = platform::fsubs(normal[1] as f64, decoded[2] as f64);
                            if pos_y < floor {
                                pos_y = floor;
                            }
                        }
                    }
                    if bc.unk_4() != 0 {
                        platform::call3(
                            0x8007_31E0,
                            actor as u32,
                            entry as u32,
                            normal.as_mut_ptr() as u32,
                        );
                    }
                    result |= value;
                }
                // 0x8007399C: 0x800705B0 also takes f1 (the contact y),
                // which it hands to 0x80070530; the Rust d_bc_get_actor has no
                // float argument, so call the original.
                let owner_of = crate::platform::guest_fn!(0x8007_05B0, fn(u32, f64) -> u32);
                let target = owner_of(actor as u32, normal[1] as f64);
                if target != 0 {
                    if kind <= 2 && platform::call2(W103_ENTRY_ACCEPT, entry as u32, target) != 0 {
                        let vtable = read_u32(target as usize + DActor::OFFSET_VPTR) as usize;
                        let function = read_u32(vtable + 0x68) as usize;
                        if platform::call2(function, target, entry as u32) != 0 {
                            DActor::at(target as usize)
                                .set_unk_34a(DActor::at(target as usize).unk_34a() | 4);
                        }
                    }
                    let callback = DBgCtr::at(entry).contact_callback_0() as usize;
                    if callback != 0 {
                        platform::call2(callback, DBgCtr::at(entry).owner(), target);
                    }
                }
            }
        }
        entry = DBgCtr::at(entry).next() as usize;
    }
    if result != 0 {
        let step = read_f32(W96_F_STEP_TIER) + MVec3::at(bc.unk_14() as usize).y();
        if step <= pos_y {
            pos_y = step;
        }
        let position = bc.unk_14() as usize;
        MVec2::at(position).set_x(pos_x);
        MVec2::at(position).set_y(pos_y);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x800728C0
// ---------------------------------------------------------------------------

/// Walks one actor's feet down the BG grid to the first floor below them.
///
/// The actor position at `+0x14` is probed once with `0x80072790`; when that
/// reports a scroll-layer entry the search starts at the returned height,
/// otherwise at `feet + r2-0x73A8`. The loop then samples every
/// `r2-0x743C` units with [`d_bc_get_unit_type`]/[`d_bc_get_unit_kind`]:
///
/// * a `0x40` kind is a slope tile: the two table floats at
///   `0x802EF488 + kind*8` give the plane, and the fixed-point product is
///   snapped to a 16-unit row;
/// * `0x4899` kinds are probed with [`d_bc_check_hit_mame_block`], whose `0`/`2` answers the
///   code turns into `row + 8` / `row + 0x10`;
/// * anything else just steps down.
///
/// # Original
/// - Ghidra: `FUN_800728c0` at `0x800728C0` (768 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800728c0_FUN_800728c0.c`
/// - observed: `FUN_802dcd70()` (the `__savegprlr_26` prologue) returns the
///   entry `r3:r4`, so `iVar7` is the actor and `pfVar13` its position pair;
///   `FUN_80072790(iVar7,&local_c0)`, the `0x40` / `0x4899` ladder, the
///   `uVar8 = (uint)-dVar15` row conversions and `FUN_802dcdbc(uVar12)`.
/// - observed: the six `ldexpf` prologue blocks only write dead locals, so
///   `f26..f31` carry no data into the body.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `owner`: actor record; `+0xEC` is its collision area byte.
/// - `position`: two-float position (`x`, `y`); only `y` is walked.
/// - `out_floor`: optional `f32` receiver for the found floor height.
///
/// # Returns
/// `1` when a floor was found, `0` otherwise.
///
/// # Side effects
/// Writes `out_floor` when non-null.
///
/// # Safety
/// `owner`, `position` and `out_floor` (when non-null) must be valid; the BG
/// grid and the `0x802EF488` table must be mapped.
///
/// # Confidence
/// medium - every branch, table index and store is literal; the masked
/// `& 0xFFFF`/`& 0xFFF0` folds are the low-word truncations the export prints
/// as `CONCAT44(0x43300000, word) & mask ^ 0x80000000`.
pub unsafe fn d_bc_check_roof_player(owner: usize, position: usize, out_floor: usize) -> u32 {
    let scroll_layer_hit_snap_point_to_grid =
        crate::platform::guest_fn!(0x8007_2790usize, fn(usize, usize) -> u32);
    let d_bc_get_unit_type = crate::platform::guest_fn!(0x8007_0BA0usize, fn(f64, f64, u32) -> u32);
    let d_bc_get_unit_kind = crate::platform::guest_fn!(0x8007_0BF0usize, fn(f64, f64, u32) -> u32);
    let d_bc_check_hit_mame_block =
        crate::platform::guest_fn!(0x8007_0A40usize, fn(f64, f64, u32) -> u32);
    let m_vec2 = MVec2::at(position);
    let area = || DBc::at(owner).unk_ec() as u32;
    let pos_x = m_vec2.x();
    let pos_y = m_vec2.y();
    let pad = read_f32(W96_F_CEILING_PAD);
    let mut probe = crate::platform::GuestLocal::at_frame(
        0x20,
        [pos_x, pos_y, 0.0f32, pos_x, pos_y + pad, 0.0f32],
    );
    let mut floor = pos_y + pad;
    // 0x80072990: a successful 0x80072790 probe already counts as "found".
    let mut result = 0u32;
    if scroll_layer_hit_snap_point_to_grid(owner, probe.as_mut_ptr() as usize) != 0 {
        floor = probe[4];
        result = 1;
    }
    let step = read_f32(W96_F_STEP_TIER);
    let scale = read_f32(W91_F_FIXED_ONE);
    let pos_x = m_vec2.x();
    let mut y = m_vec2.y();
    let truncate = |v: f32| if v.is_nan() { i32::MIN } else { v as i32 };
    loop {
        if !(floor >= y) {
            break;
        }
        let type_word = d_bc_get_unit_type(pos_x as f64, y as f64, area());
        let info = d_bc_get_unit_kind(pos_x as f64, y as f64, area());
        let row = truncate(-y) as u32;
        if type_word & 0x40 != 0 {
            let index = (info & 0xff) as usize * 8;
            let slope =
                crate::game::layouts::GlbW107TblSlopeBAt802ef488::at(W107_TBL_SLOPE_B as usize)
                    .unk_0(index);
            let cross =
                crate::game::layouts::GlbW107TblSlopeBAt802ef488::at(W107_TBL_SLOPE_B as usize)
                    .unk_4(index);
            // observed 0x80072A0C / 0x80075E18 `lfs r0,0x4(reg)` (the position
            // argument, loop invariant) and the following `fmuls f3,f5,f0`.
            let fixed_y = truncate(scale * m_vec2.y());
            let fixed_slope = truncate(scale * slope);
            let blend = fixed_slope as f32 + (fixed_y as u32 & 0xffff) as f32 * cross;
            floor = -((row & 0xfff0) as f32 + truncate(blend) as f32 / scale);
            result = 1;
            break;
        }
        if type_word & 0x4899 != 0 {
            let kind = d_bc_check_hit_mame_block(pos_x as f64, y as f64, area());
            if kind == 0 {
                // observed 0x80072AFC / 0x80075F08 `neg r0,r0` before the
                // conversion: the arm starts from the negative of the masked word.
                floor = -(((row & 0xfff8) + 8) as f32);
                result = 1;
            } else if kind == 2 {
                // observed 0x80072B14/1C and 0x80075F20/28: `addi 16` then `neg`.
                floor = -((((row & 0xfff0) as i32) + 0x10) as f32);
                result = 1;
            }
            if result != 0 {
                break;
            }
        }
        y += step;
    }
    if result != 0 {
        if floor < pos_y {
            floor = pos_y;
        }
        if out_floor != 0 {
            write_f32(out_floor, floor);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80073FC0
// ---------------------------------------------------------------------------

/// Scans the scroll-layer list around one actor and applies the contact bits.
///
/// The body first asks `0x80072F10` for the actor's decoded position triplet,
/// rebases it on the actor's `+0x14` position, and then walks the
/// `r13-0x58A0` list. Each entry that `0x80080E40` accepts and that
/// [`scroll_layer_edge_probe_keep_highest_contact`] reports a contact for gets a midpoint probe block
/// `(x_centre + angle, y_centre, 0)` and the `+0xD0` attribute ladder:
/// the `0x200`/`0x80`/`0x100`/`0x400` flags set the `0x20000000`,
/// `0x80000000`, `0x40000000` and `0x100` answer bits and raise the entry's
/// `+0xD8` marker. A kind of `0`..`2` then runs the two virtual hooks.
///
/// # Original
/// - Ghidra: `FUN_80073fc0` at `0x80073FC0` (1040 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80073fc0_FUN_80073fc0.c`
/// - observed: `FUN_802dcd68()` (the `__savegprlr_24` prologue) keeps the
///   entry `r3`/`r4`, so `iVar6` is the actor and `uVar12` its second word;
///   `extraout_f1` is the caller's angle; `FUN_80072f10`, the
///   `FUN_80080e40`/`FUN_80073bc0` pair, the `+0xc4` mode store and the
///   `clz`-based `kind - 2 < 3` test are all literal.
/// - observed: `local_94` is never assigned directly; it is the second float
///   of the `auStack_98` block that `FUN_80073bc0` fills.
/// - Removed: the two modelled `_restgpr_24` epilogue calls (`0x802DCDB4`).
///   it only restores registers.
///
/// # Arguments
/// - `angle`: bearing offset added to the entry's x midpoint (`f1`).
/// - `owner`: actor record (`+0x14` position, `+0xEC` area byte).
/// - `token`: second word forwarded to `0x80080E40` and stored into `+0x5C`.
///
/// # Returns
/// The accumulated answer bits (`0x20000000`, `0x40000000`, `0x80000000`,
/// `0x100`, `0x40`) or `0` when nothing matched.
///
/// # Side effects
/// May write the entry's `+0xC4`, `+0xD8`, the actor's `+0x34A`, the
/// `+0x5C` entry pointer, the actor position `y` (`+0x14`) and the
/// `[entry+0x44]` virtual hook.
///
/// # Safety
/// The actor, both position vectors, the scroll list and the two virtual
/// hooks must be valid; the BG grid must be mapped.
///
/// # Confidence
/// medium - every compare, store and call site is literal; the `local_94`
/// reading is inferred from the `auStack_98` block layout, and the two
/// virtual offsets (`+0x60`/`+0x68`, `+0x44`) are read from the record.
pub unsafe fn d_bc_check_obj_head(angle: f64, owner: u32, token: u32) -> u32 {
    let actor = owner as usize;
    let decoded = crate::platform::GuestLocal::at_frame_unwritten(0x48, [0f32; 3]);
    let mut result = 0u32;
    if platform::call2(0x8007_2F10, actor as u32, decoded.as_mut_ptr() as u32) == 0 {
        return 0;
    }
    let position = DBc::at(actor).unk_14() as usize;
    let pos_x = MVec2::at(position).x();
    let pos_y = MVec2::at(position).y();
    let point = crate::platform::GuestLocal::at_frame(
        0x30,
        [decoded[0] + pos_x, decoded[1] + pos_x, decoded[2] + pos_y],
    );
    let normal = crate::platform::GuestLocal::at_frame_unwritten(0x18, [0f32; 3]);
    let half = read_f32(W103_F_73F4);
    let zero = read_f32(W91_F_ZERO);
    let mut saved = crate::platform::GuestLocal::at_frame(
        0x3c,
        [pos_x, pos_y, crate::platform::read_f32(position + 8)],
    );
    let _ = saved.as_ptr();
    // 0x800740A0: `0x80073BC0` (f1 = the angle as received, r3 = actor,
    // r4 = entry, r5 = point, r6 = normal), in its own frame.
    let probe = crate::platform::guest_fn!(0x8007_3BC0usize, fn(f64, u32, u32, u32, u32) -> u32);
    let mut entry = read_u32(W33_G_SCROLL_HEAD) as usize;
    while entry != 0 {
        if platform::call4(W101_ACTOR_FILTER, entry as u32, actor as u32, token, 2) != 0
            && probe(
                angle,
                actor as u32,
                entry as u32,
                point.as_mut_ptr() as u32,
                normal.as_mut_ptr() as u32,
            ) != 0
        {
            let kind = DBgCtr::at(entry).mode();
            let mut bits = 0x2000_0000u32;
            let mut contact = crate::platform::GuestLocal::at_frame(0x24, [0f32; 3]);
            let centre_x =
                (DBgCtr::at(entry).corner_0().x() + DBgCtr::at(entry).corner_2().x()) * half;
            contact[0] = platform::fadds(centre_x as f64, angle);
            contact[1] =
                (DBgCtr::at(entry).corner_0().y() + DBgCtr::at(entry).corner_2().y()) * half;
            contact[2] = zero;
            if (kind as u32).wrapping_sub(5) < 3 {
                platform::call4(
                    0x8007_4FF0,
                    actor as u32,
                    entry as u32,
                    contact.as_mut_ptr() as u32,
                    token,
                );
            } else {
                DBc::at(actor).set_unk_c4(0);
                let flags = DBgCtr::at(entry).flags();
                if flags & 0x100_0000 != 0 {
                    DBc::at(actor).set_unk_c4(2);
                }
                if flags & 0x200_0000 != 0 {
                    DBc::at(actor).set_unk_c4(1);
                }
                if token & 0x800_0000 == 0 || flags & 0x20 == 0 {
                    if token & 0x4000 == 0 || (flags & 0x40 == 0 && flags & 0x100 == 0) {
                        let body = DBc::at(actor).unk_4();
                        if body != 0
                            && (read_f32(W91_F_ZERO) < DBaseActor::at(body as usize).speed().y()
                                || token & 0x400_0000 != 0)
                        {
                            if flags & 0x200 != 0 && token & 0x10_0000 != 0 {
                                bits = 0xa000_0000;
                                DBgCtr::at(entry)
                                    .set_rev_state(DBgCtr::at(entry).rev_state() | 0x20);
                            }
                            if flags & 0x80 != 0 {
                                if token & 0x80_0000 == 0 {
                                    if token & 0x40_0000 != 0 {
                                        bits |= 0x8000_0000;
                                        DBgCtr::at(entry)
                                            .set_rev_state(DBgCtr::at(entry).rev_state() | 0x20);
                                    }
                                } else {
                                    bits |= 0x4000_0000;
                                    DBgCtr::at(entry)
                                        .set_rev_state(DBgCtr::at(entry).rev_state() | 8);
                                }
                            }
                            if flags & 0x100 != 0 && token & 0xc0_0000 != 0 {
                                bits |= 0x4000_0000;
                                DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 8);
                            }
                            if flags & 0x400 != 0 && token & 0x200_0000 != 0 {
                                bits |= 0x100;
                                DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 8);
                            }
                        }
                        // 0x80074260: `token & 0x10000000` drops the 0x04000000
                        // answer bit again (rlwinm r27,r27,0,6,4).
                        if token & 0x1000_0000 != 0 && bits & 0x4000_0000 != 0 {
                            bits &= 0xfbff_ffff;
                        }
                        if platform::call2(W107_CALL_80081030, entry as u32, token) != 0 {
                            saved[1] = platform::fsubs(normal[1] as f64, decoded[2] as f64);
                        }
                    } else {
                        bits = 0x4000_0000;
                        DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 2);
                    }
                } else {
                    bits = 0x4000_0000;
                    DBgCtr::at(entry).set_rev_state(DBgCtr::at(entry).rev_state() | 4);
                }
                if DBc::at(actor).unk_4() != 0 {
                    DBc::at(actor).set_unk_5c(entry as u32);
                }
                result |= bits;
            }
            // 0x800742AC: f1 = the float at r1+0x1C, i.e. `normal[1]` (r1+0x18 is `normal`).
            let player = crate::platform::guest_fn!(0x8007_05B0usize, fn(u32, f32) -> u32)(
                actor as u32,
                normal[1],
            );
            if player != 0 {
                // 0x800742C4 reloads mode after the calls and tests exactly 0, 1 or 2.
                if (DBgCtr::at(entry).mode() as u32) <= 2
                    && platform::call2(W107_CALL_80080D40, entry as u32, player) != 0
                {
                    let vtable = read_u32(player as usize + DActor::OFFSET_VPTR) as usize;
                    let hook = crate::platform::guest_fn!(
                        read_u32(vtable + 0x68) as usize,
                        fn(u32, u32) -> u32
                    );
                    if hook(player, entry as u32) != 0 {
                        DActor::at(player as usize)
                            .set_unk_34a(DActor::at(player as usize).unk_34a() | 8);
                    }
                }
                let callback = DBgCtr::at(entry).contact_callback_1();
                if callback != 0 {
                    let f = crate::platform::guest_fn!(callback as usize, fn(u32, u32));
                    f(DBgCtr::at(entry).owner(), player);
                }
            }
        }
        entry = DBgCtr::at(entry).next() as usize;
    }
    if result != 0 {
        // 0x80074364: the position pointer and its y are read again here.
        let position = DBc::at(actor).unk_14() as usize;
        let limit = MVec2::at(position).y() - read_f32(W96_F_STEP_TIER);
        if saved[1] <= limit {
            saved[1] = limit;
        }
        MVec2::at(position).set_x(saved[0]);
        let position = DBc::at(actor).unk_14() as usize;
        MVec2::at(position).set_y(saved[1]);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80074AF0
// ---------------------------------------------------------------------------

/// Lane-aware twin of [`d_bc_check_obj_head`], reading the segment solver instead.
///
/// The entry's decoded triplet comes from `0x80073070`; the body rebases it on
/// the actor's `+0x14` position and asks [`scroll_layer_segment_height_under_actor`] per scroll-layer
/// entry. A hit runs the `+0xD0` attribute ladder with the lane-scaled answer
/// bits (`4`, `0x40`, `0x10`, `0x200`, `0x100`, `1 << lane`), stores the entry
/// into `+0x60` and `+0x64 + lane*4`, and finally runs the per-player hooks.
/// When anything matched, the actor x is pulled back inside
/// `±8.0f` (`r2-0x743C`) of its wrapped position.
///
/// # Original
/// - Ghidra: `FUN_80074af0` at `0x80074AF0` (1280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80074af0_FUN_80074af0.c`
/// - observed: `FUN_802dcd58()` (`__savegprlr_20`) keeps `r3`/`r4`;
///   `extraout_f1` is the angle; `FUN_80073070`, `FUN_80074470`,
///   `FUN_80074ff0`, the `0x80080e40`/`0x80081030`/`0x80080d80` filters, the
///   `r13-0x7d38` byte table and `FUN_802dcda4(uVar7)` are literal.
/// - observed: the five `ldexpf` prologue blocks only write dead locals.
/// - Removed: the two modelled `_restgpr_20` epilogue calls (`0x802DCDA4`).
///   it only restores registers.
///
/// # Arguments
/// - `angle`: bearing offset (`f1`) added to every x coordinate.
/// - `owner`: actor record (`+0x04` player, `+0x14` position, `+0x60`/`+0x64`
///   last entries).
/// - `token`: the caller's second word, tested by the `+0xD0` attribute ladder.
/// - `lane`: `0`..`3`, selecting the answer bit, the entry slot and the
///   `r13-0x7D38` byte.
///
/// # Returns
/// The accumulated answer bits, or `0` when no entry matched.
///
/// # Side effects
/// Writes the entry's `+0xD8`, the actor's `+0x60`/`+0x64+n*4` and `+0x34A`
/// of the player, the actor x at `+0x14`, and runs the two virtual hooks.
///
/// # Safety
/// The actor, the scroll list and the player objects must be live; the BG grid
/// and the two tables must be mapped.
///
/// # Confidence
/// medium - every branch and store is literal. The `FUN_8005f900()` call
/// arrives with no printed argument; the player index is rebuilt the way
/// [`d_bc_get_actor`] already documents it.
pub unsafe fn d_bc_check_obj_wall(angle: f64, owner: u32, token: u32, lane: u32) -> u32 {
    let actor = owner as usize;
    let mut decoded = crate::platform::GuestLocal::new( [0f32; 3]);
    let mut result = 0u32;
    // `r5` (the lane) passes straight through to `0x80073070` as its mirror flag.
    if d_bc_get_wall_ofs(actor, decoded.as_mut_ptr() as usize, lane) == 0 {
        return 0;
    }
    let position = DBc::at(actor).unk_14() as usize;
    let pos_x = MVec2::at(position).x();
    let pos_y = MVec2::at(position).y();
    let half = read_f32(W103_F_73F4);
    let zero = read_f32(W91_F_ZERO);
    // `f29 = lfs r2-0x7380` (`0x8042BD00`, 0.9f).
    let push = read_f32(SDA2_BASE - 0x7380);
    let one = read_f32(W91_F_ONE);
    let mut x = pos_x;
    // 0x80074C0C: `0x80074470` (f1 = the angle, r3 = actor, r4 = entry,
    // r5 = lane, r6 = point, r7 = out), in its own frame.
    let solve = |angle: f64, actor: u32, entry: u32, lane: u32, point: u32, out: u32| {
        platform::in_frame(0x8007_4470, || unsafe {
            crate::game::stage::scroll_layer_segment_height_under_actor(angle, actor as usize, entry as usize, lane, point as usize, out as usize)
        })
    };
    let mut item = read_u32(W33_G_SCROLL_HEAD) as usize;
    while item != 0 {
        if platform::call4(W101_ACTOR_FILTER, item as u32, actor as u32, token, lane & 0xff) != 0 {
            // The x is the working x at `0x48(r1)` (already pulled back by an
            // earlier entry); the original keeps its own copy at `0x3C(r1)`.
            let point_x = decoded[0] + x;
            let mut point = crate::platform::GuestLocal::new( [
                point_x,
                decoded[1] + pos_y,
                decoded[2] + pos_y,
            ]);
            let mut out = crate::platform::GuestLocal::new( [0f32; 3]);
            let hit = solve(
                angle,
                actor as u32,
                item as u32,
                lane,
                point.as_mut_ptr() as u32,
                out.as_mut_ptr() as u32,
            );
            if hit != 0 {
                let mut answer = 0u32;
                let mut centre = crate::platform::GuestLocal::new( [
                    (DBgCtr::at(item).corner_0().x() + DBgCtr::at(item).corner_2().x()) * half + angle as f32,
                    (DBgCtr::at(item).corner_0().y() + DBgCtr::at(item).corner_2().y()) * half,
                    zero,
                ]);
                if (DBgCtr::at(item).mode() as u32).wrapping_sub(5) < 3 {
                    crate::platform::in_frame(0x8007_4FF0, || d_bc_get_obj_bg_coin(actor as u32, item, centre.as_mut_ptr() as u32, token));
                } else {
                    let mut bits = (4u32 << lane) | (0x40u32 << lane);
                    if hit & 8 != 0 {
                        bits |= 0x10u32 << lane;
                    }
                    let flags = DBgCtr::at(item).flags();
                    if token & 0x800_0000 == 0 || flags & 0x20 == 0 {
                        if token & 0x4000 == 0 || flags & 0x40 == 0 {
                            if flags & 0x200 != 0 && token & 0x10_0000 != 0 {
                                bits |= 0x200;
                                DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 0x20);
                            }
                            if flags & 0x100 != 0 && token & 0xc0_0000 != 0 {
                                bits |= 0x100;
                                DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 8);
                            }
                            if flags & 0x80 != 0 {
                                if token & 0x80_0000 == 0 {
                                    if token & 0x40_0000 != 0 {
                                        bits |= 0x200;
                                        DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 0x20);
                                    }
                                } else {
                                    bits |= 0x100;
                                    DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 8);
                                }
                            }
                            if flags & 0x400 != 0 && token & 0x200_0000 != 0 {
                                bits |= 0x100;
                                DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 8);
                            }
                            bits |= 1u32 << lane;
                            if token & 0x1000_0000 != 0 && bits & 0x100 != 0 {
                                bits &= !(1u32 << lane);
                            }
                            if platform::call2(W107_CALL_80081030, item as u32, token) != 0 {
                                if lane != 0 {
                                    let delta = point_x - (out[0] - one);
                                    if delta <= 0.0f32 {
                                        x -= delta;
                                    }
                                } else {
                                    let delta = point_x - (push + out[0]);
                                    if 0.0f32 <= delta {
                                        x -= delta;
                                    }
                                }
                            }
                            answer = bits;
                            if DBc::at(actor).unk_99() != 0xff {
                                answer = bits | 0x1000;
                                if hit == 2 {
                                    answer = bits | 0x800;
                                }
                            }
                        } else {
                            DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 2);
                            answer = 0x100;
                        }
                    } else {
                        DBgCtr::at(item).set_rev_state(DBgCtr::at(item).rev_state() | 4);
                        answer = 0x100;
                    }
                    if DBc::at(actor).unk_4() != 0 {
                        DBc::at(actor).set_unk_60(item as u32);
                        crate::game::layouts::RecDBcCheckObjWallActor::at(actor as usize).set_unk_64(lane as usize, item as u32);
                    }
                }
                result |= answer;
                let mut player = DBc::at(actor).unk_4();
                if DBc::at(actor).unk_99() != 0xff && hit == 2 {
                    // `extsb r3,r0` of `actor[+0x99]` goes straight to `0x8005F900`.
                    player = platform::call1(
                        W83_CALL_8005F900,
                        DBc::at(actor).unk_99() as i8 as i32 as u32,
                    );
                }
                if player != 0 {
                    // `cntlzw` of `kind`, `kind-1`, `kind-2`: exactly 0, 1 or 2.
                    let kind = crate::game::layouts::RecDBcCheckObjWallItem::at(item as usize).mode();
                    if kind <= 2
                        && platform::call3(
                            W107_CALL_80080D80,
                            item as u32,
                            player,
                            lane & 0xff,
                        ) != 0
                    {
                        let vtable = read_u32(player as usize + DActor::OFFSET_VPTR) as usize;
                        let hook = crate::platform::guest_fn!(read_u32(vtable + 0x68) as usize, fn(u32, u32) -> u32);
                        if hook(player, item as u32) != 0 {
                            DActor::at(player as usize).set_unk_34a(DActor::at(player as usize).unk_34a()
                                    // `lwzx` of a word table, low byte kept.
                                    | read_u32(SDA_BASE - 0x7d38 + (lane as usize & 1) * 4) as u8,
                            );
                        }
                    }
                    let callback = DBgCtr::at(item).contact_callback_2();
                    if callback != 0 {
                        let f = crate::platform::guest_fn!(callback as usize, fn(u32, u32, u32));
                        f(DBgCtr::at(item).owner(), player, lane & 0xff);
                    }
                }
            }
        }
        item = DBgCtr::at(item).next() as usize;
    }
    if result != 0 {
        let position = DBc::at(actor).unk_14() as usize;
        let wrapped = call1_f64(W107_CALL_80101AA0, MVec2::at(position).x() as f64) as f32;
        // `lfs r2-0x743C` (`0x8042BC44`, 8.0f) bounds the pull-back.
        let reach = read_f32(W96_F_STEP_TIER);
        if reach + wrapped <= x {
            x = reach + wrapped;
        }
        if x <= wrapped - reach {
            x = wrapped - reach;
        }
        MVec2::at(position).set_x(x);
        let position = DBc::at(actor).unk_14() as usize;
        MVec2::at(position).set_y(pos_y);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80075CA0
// ---------------------------------------------------------------------------

/// Looks upwards for the ceiling above an actor: probes straight up from the given
/// point, through tiles and then solid objects.
///
/// The start is `y + r2-0x73A8`, clamped to `0.0f`; `0x800766F0` may replace it
/// with a segment hit. The loop then walks down by `r2-0x743C`, sampling
/// [`d_bc_get_unit_type`]/[`d_bc_get_unit_kind`] until the current row is below the last
/// floor. `0x40` kinds are slope tiles (normal pair at `0x802EF488`) and
/// `0x4899` kinds are snapped with `0x80070A40`.
///
/// # Original
/// - Ghidra: `FUN_80075ca0` at `0x80075CA0` (812 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075ca0_FUN_80075ca0.c`
/// - observed: `FUN_802dcd70()` (`__savegprlr_26`) keeps `r3`/`r4`, so
///   `pfVar8` is the position and `uVar19` the out pointer; the
///   `0x73A8` lift, the `0.0f` clamp, the `0x40` slope arm and the
///   `0x4899` snap arm are literal.
/// - observed: the six `ldexpf` prologue blocks only write dead locals.
/// - Removed: the modelled `_restgpr_26` epilogue call (`0x802DCDBC`).
///   it only restores registers.
///
/// # Arguments
/// - `position`: two-float position (`x`, `y`).
/// - `out_floor`: optional `f32` receiver for the found floor.
/// - `layer`: collision layer/area byte forwarded to the three probes.
/// - `mask`: entry mask forwarded to `0x800766F0`.
///
/// # Returns
/// `1` when a floor was found, `0` otherwise.
///
/// # Side effects
/// Writes `out_floor` when non-null.
///
/// # Safety
/// `position` and `out_floor` (when non-null) must be valid; the BG grid and
/// the `0x802EF488` table must be mapped.
///
/// # Confidence
/// medium - every branch and store is literal; the masked folds are the
/// low-word truncations of the `CONCAT44(0x43300000, word)` idiom.
pub unsafe fn d_bc_check_tenjou(position: usize, out_floor: usize, layer: u32, mask: u32) -> u32 {
    let scroll_layer_find_entry_word =
        crate::platform::guest_fn!(0x8007_66F0usize, fn(usize, u32, u32, u32) -> u32);
    let d_bc_get_unit_type = crate::platform::guest_fn!(0x8007_0BA0usize, fn(f64, f64, u32) -> u32);
    let d_bc_get_unit_kind = crate::platform::guest_fn!(0x8007_0BF0usize, fn(f64, f64, u32) -> u32);
    let d_bc_check_hit_mame_block =
        crate::platform::guest_fn!(0x8007_0A40usize, fn(f64, f64, u32) -> u32);
    let m_vec2 = MVec2::at(position);
    let pos_x = m_vec2.x();
    let pos_y = m_vec2.y();
    let pad = read_f32(W96_F_CEILING_PAD);
    let mut start = pos_y + pad;
    if read_f32(W91_F_ZERO) <= start {
        start = read_f32(W91_F_ZERO);
    }
    let mut probe =
        crate::platform::GuestLocal::at_frame(0x20, [pos_x, pos_y, 0.0f32, pos_x, start, 0.0f32]);
    let mut floor = start;
    let mut result = 0u32;
    if scroll_layer_find_entry_word(probe.as_mut_ptr() as usize, 0, mask, layer) != 0 {
        // observed 0x80075D9C: a probe hit already counts as found (`li r31,1`).
        floor = probe[4];
        result = 1;
    }
    let step = read_f32(W96_F_STEP_TIER);
    let scale = read_f32(W91_F_FIXED_ONE);
    let pos_x = m_vec2.x();
    let mut y = m_vec2.y();
    let truncate = |v: f32| if v.is_nan() { i32::MIN } else { v as i32 };
    loop {
        if !(floor >= y) {
            break;
        }
        let type_word = d_bc_get_unit_type(pos_x as f64, y as f64, layer);
        let info = d_bc_get_unit_kind(pos_x as f64, y as f64, layer);
        let row = truncate(-y) as u32;
        if type_word & 0x40 != 0 {
            let index = (info & 0xff) as usize * 8;
            let slope =
                crate::game::layouts::GlbW107TblSlopeBAt802ef488::at(W107_TBL_SLOPE_B as usize)
                    .unk_0(index);
            let cross =
                crate::game::layouts::GlbW107TblSlopeBAt802ef488::at(W107_TBL_SLOPE_B as usize)
                    .unk_4(index);
            // observed 0x80072A0C / 0x80075E18 `lfs r0,0x4(reg)` (the position
            // argument, loop invariant) and the following `fmuls f3,f5,f0`.
            let fixed_y = truncate(scale * m_vec2.y());
            let fixed_slope = truncate(scale * slope);
            let blend = fixed_slope as f32 + (fixed_y as u32 & 0xffff) as f32 * cross;
            floor = -((row & 0xfff0) as f32 + truncate(blend) as f32 / scale);
            result = 1;
            break;
        }
        if type_word & 0x4899 != 0 {
            let kind = d_bc_check_hit_mame_block(pos_x as f64, y as f64, layer);
            if kind == 0 {
                // observed 0x80072AFC / 0x80075F08 `neg r0,r0` before the
                // conversion: the arm starts from the negative of the masked word.
                floor = -(((row & 0xfff8) + 8) as f32);
                result = 1;
            } else if kind == 2 {
                // observed 0x80072B14/1C and 0x80075F20/28: `addi 16` then `neg`.
                floor = -((((row & 0xfff0) as i32) + 0x10) as f32);
                result = 1;
            }
            if result != 0 {
                break;
            }
        }
        // observed 0x80075F3C: the found flag ends the search only on the
        // `0x4899` arm (0x80075EC4 jumps straight to the step for the rest);
        // otherwise it steps up (`fadds f27,f27,f31`, +8).
        y += step;
    }
    if result != 0 {
        if floor < pos_y {
            floor = pos_y;
        }
        if out_floor != 0 {
            write_f32(out_floor, floor);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x80075FD0
// ---------------------------------------------------------------------------

/// Sweeps a segment across the stage and returns the first blocking cell.
///
/// The query `0x800766F0` is run first on the six-float point pair. When it
/// hits, the pair is collapsed to the hit point and returned directly when both
/// endpoints already coincide. Otherwise the body walks from `start` toward
/// `end` in `1.0` steps, reclassifying each new `/8` cell through `0x80070A40`;
/// a class `2` result re-probes the `/16` cell with `0x80070BA0`/`0x80070BF0`
/// and, for the `0x60` slope bits, intersects the segment with the slope tile
/// through `0x802390D0`.
///
/// # Original
/// - Ghidra: `FUN_80075fd0` at `0x80075FD0` (1368 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075fd0_FUN_80075fd0.c`
/// - observed: the `FUN_802dcd50` save pair, the
///   `FUN_800766f0(&local_f0,0,param_5,...)` query, the `<<3`/`<<4` grid
///   latches, the `0x80070A40` class walk, the `0x819`/`0x60` bit tests, the
///   `&DAT_802ef3f0`/`&DAT_802ef488` slope tables, the `0x802390d0` rectangle
///   distance and the `FUN_802dcd9c(uVar10)` epilogue.
/// - observed: the `unaff_GQR0` prologue only fills dead locals.
/// - Removed: the two modelled `_restgpr_18` epilogue calls (`0x802DCD9C`).
///   it only restores registers.
///
/// # Arguments
/// - `start`: two readable floats, the segment origin.
/// - `end`: two readable floats, the segment target.
/// - `out`: optional float destination for the hit x.
/// - `layer`: layer mask passed to the cell probes.
/// - `mode`: mask passed to `0x800766F0`.
/// - `flag`: optional word destination for the query kind.
///
/// # Returns
/// `1` when a hit was found (and the outputs were written), `0` otherwise.
///
/// # Side effects
/// Writes `out` and `flag`; the callees update the probe caches.
///
/// # Safety
/// Both points must be readable, `out`/`flag` either null or writable, and the
/// camera owner must be live for the `+0x8FE70` bound.
///
/// # Confidence
/// high - every branch, offset and arithmetic trick is literal; checked against
/// the listing (2026-12-01): `0x800766F0(r1+0x70, 0, mode (r7), layer (r6))`,
/// and the two six-float boxes handed to `0x802390D0` are the original's
/// `r1+0x70`/`r1+0x58` slots, with `t` at `r1+8` and the scan x at `r1+0xC`.
pub unsafe fn d_bc_check_wall_5fd0(
    start: usize,
    end: usize,
    out: usize,
    layer: u32,
    mode: u32,
    flag: usize,) -> u32 {
    let m_vec2 = MVec2::at(start);
    let m_vec2_view = MVec2::at(end);
    let zero = read_f32(W91_F_ZERO);
    let x0 = m_vec2.x();
    let y0 = m_vec2.y();
    let mut x1 = m_vec2_view.x();
    let mut y1 = m_vec2_view.y();
    let mut z1 = zero;
    // observed: `addi r3,r1,0x70`, the six words stored at `0x70..0x84(r1)`.
    let block = crate::platform::GuestLocal::at_frame(0x70, [x0, y0, zero, x1, y1, zero]);
    let hit = platform::call4(
        W109_CALL_800766F0,
        block.as_mut_ptr() as u32,
        0,
        mode,
        layer,
    );
    // f29 / r28 / r27 of the original: the query's hit x, kind and "valid".
    let mut hit_x = zero;
    let mut hit_kind = 0u32;
    let mut valid = false;
    if hit != 0 {
        valid = true;
        hit_kind = hit;
        x1 = block[3];
        y1 = block[4];
        z1 = block[5];
        hit_x = block[3];
        // 0x800760CC: the end is compared with the saved start (0x4C..0x54),
        // not with the block's first three floats.
        if x0 == x1 && y0 == y1 && zero == z1 {
            if out != 0 {
                write_f32(out, hit_x);
            }
            if flag != 0 {
                write_u32(flag, hit);
            }
            return 1;
        }
    }
    let step = ((y1 - y0) / (x1 - x0)).abs();
    let camera = read_u32(G_CAMERA_OWNER);
    let left = call1_f32(W109_CALL_800789A0, camera);
    // r24/r23 (the /8 cell) and r26/r25 (the /16 cell); every compare
    // sign-extends them first (extsh).
    let mut grid_x3 = left as i32;
    let mut grid_y3 = DBg::at(camera as usize).area_bottom() as i32;
    let mut grid_x4 = grid_x3;
    let mut grid_y4 = grid_y3;
    let ext = |v: i32| v as i16 as i32;
    let one = read_f32(W91_F_ONE);
    let sixteen = read_f32(W109_F_16_ALT);
    let limit = read_f32(W109_F_0_1_7408);
    // observed: `stfs f0,0xC(r1)` / `addi r3,r1,0xC` for `0x8015F470`.
    let scan_x = crate::platform::GuestLocal::at_frame(0xC, x0);
    // f28: advanced with fadds, so it stays single precision.
    let mut scan_y = y0;
    loop {
        if *scan_x == x1 {
            break;
        }
        // 0x800761B8 calls the thunk 0x8015F470, which branches here.
        call_f64x2_ptr(
            W109_CALL_8015F480,
            x1 as f64,
            one as f64,
            (scan_x.as_mut_ptr() as *mut f32) as u32,
        );
        let cx = *scan_x as i32;
        let cy = scan_y as i32;
        if ext(grid_x3) != ext(cx) >> 3 || ext(grid_y3) != ext(cy) >> 3 {
            // 0x8007622C: srawi of the extsh'd word.
            grid_x3 = ext(cx) >> 3;
            grid_y3 = ext(cy) >> 3;
            let class = call_f64_f64_u32(W109_CALL_80070A40, *scan_x as f64, scan_y as f64, layer);
            if class == 0 {
                if out != 0 {
                    write_f32(out, *scan_x);
                }
                return 1;
            }
            if class == 2 && (ext(grid_x4) != ext(cx) >> 4 || ext(grid_y4) != ext(cy) >> 4) {
                grid_x4 = ext(cx) >> 4;
                grid_y4 = ext(cy) >> 4;
                let bits = call_f64_f64_u32(W109_CALL_80070BA0, *scan_x as f64, scan_y as f64, layer);
                let depth = call_f64_f64_u32(W109_CALL_80070BF0, *scan_x as f64, scan_y as f64, layer);
                if bits & 0x819 != 0 {
                    if out != 0 {
                        write_f32(out, *scan_x);
                    }
                    return 1;
                }
                if bits & 0x60 != 0 {
                    let index = ((depth << 3) & 0x7f8) as usize;
                    let (table, slope) = if bits & 0x40 != 0 {
                        (W109_TBL_SLOPE_B, -crate::game::layouts::GlbW109TblSlopeBAt802ef488::at(W109_TBL_SLOPE_B as usize).unk_4(index))
                    } else {
                        (W109_TBL_SLOPE_A, crate::game::layouts::GlbW109TblSlopeAAt802ef3f0::at(W109_TBL_SLOPE_A as usize).unk_4(index))
                    };
                    let dx = platform::fsubs(x1 as f64, x0 as f64);
                    if platform::fmuls(slope as f64, dx as f64) < zero {
                        // 0x80076354..0x80076430: the second box is six
                        // floats: (x cell, top, z1, x cell + 16, top - 16 *
                        // the table's slope, z1); the first is the query's
                        // own block at r1+0x70.
                        let y_start = m_vec2.y();
                        let raw0 = crate::game::layouts::RecDBcCheckWall5fd0Table::at(table as usize).unk_0(index);
                        let raw4 = crate::game::layouts::RecDBcCheckWall5fd0Table::at(table as usize).unk_4(index);
                        let y_field = (((-y_start) as i32) & 0xfff0) as f32;
                        let x_field = ((cx & 0xfff0) as i16) as f32;
                        let top = -platform::fadds(y_field as f64, raw0 as f64);
                        let x_high = platform::fadds(sixteen as f64, x_field as f64);
                        let rise = platform::fmuls(sixteen as f64, raw4 as f64);
                        let y_low = platform::fsubs(top as f64, rise as f64);
                        // observed: `addi r4,r1,0x58`, stored at `0x58..0x6C(r1)`.
                        let block_b = crate::platform::GuestLocal::at_frame(0x58, [
                            x_field, top, z1, x_high, y_low, z1,
                        ]);
                        let t = crate::platform::GuestLocal::<f32>::at_frame_unwritten(0x8, 0.0f32);
                        let distance = call3_ptr_f64(
                            W109_CALL_802390D0,
                            block.as_mut_ptr() as u32,
                            block_b.as_mut_ptr() as u32,
                            (t.as_mut_ptr() as *mut f32) as u32,
                            0,
                        );
                        if (limit as f64) > distance {
                            if out != 0 {
                                // 0x80076454: x0 + (x1 - x0) * t, all singles.
                                let span = platform::fsubs(x1 as f64, x0 as f64);
                                let along = platform::fmuls(span as f64, *t as f64);
                                write_f32(out, platform::fadds(x0 as f64, along as f64));
                            }
                            return 1;
                        }
                    }
                }
            }
        }
        scan_y = platform::fadds(scan_y as f64, step as f64);
    }
    if valid {
        // 0x800764B4: the query's hit x (f29), not the old end.
        if out != 0 {
            write_f32(out, hit_x);
        }
        if flag != 0 {
            write_u32(flag, hit_kind);
        }
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x80075820
// ---------------------------------------------------------------------------

/// Finds the first ground/slope hit below a point on one scroll layer.
///
/// The body starts from the three-float point at `origin` and drops it by
/// `256.0`; the optional `0x800DAA10` probe and the mode `-1` rectangle query
/// `0x800766F0` seed a hit. It then walks downward in `8.0` steps, reading
/// `0x80070BA0`/`0x80070BF0` for each `/8` cell, resolving the `0x20` slope bit
/// into a height through the `0x802EF3F0` table, and otherwise classifying the
/// cell through `0x80070A40`.
///
/// # Original
/// - Ghidra: `FUN_80075820` at `0x80075820` (1144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80075820_FUN_80075820.c`
/// - observed: the `FUN_802dcd50` save pair, `FUN_800daa10(&local_f4,
///   &local_104, local_108)`, the `FUN_800766f0(&local_e8, local_108, param_5,
///   param_4)` query, the `<<3` grid walk with `dVar18` `8.0`, the `0x20` and
///   `0x88899` bit arms, the `0x802EF3F0`/`0x802EF548` tables and
///   `FUN_802dcd9c(uVar13)`.
/// - observed: all eight `unaff_GQR0` prologue blocks write dead locals.
/// - Removed: the modelled `_restgpr_18` epilogue call (`0x802DCD9C`).
///   it only restores registers.
///
/// # Arguments
/// - `origin`: three readable floats, the start point.
/// - `out_value`: optional `float` destination for the hit height.
/// - `out_tile`: optional `u16` destination for the hit tile id.
/// - `layer`: layer word passed to the probes.
/// - `mask`: mask passed to `0x800766F0`.
/// - `mode`: layer selector; `-1` enables the rectangle query.
/// - `kind`: optional word destination for the hit source (`1`/`2`).
/// - `flag`: `1` enables the `0x8000` blocked test.
///
/// # Returns
/// `1` when a hit was found, `0` otherwise.
///
/// # Side effects
/// Writes the three optional outputs.
///
/// # Safety
/// `origin` must hold three floats and the outputs must be null or writable;
/// the stage probe tables must be initialised.
///
/// # Confidence
/// medium - every branch, offset and table lookup is literal; the
/// `CONCAT44`/`XOR` sequences are rewritten as [`w101_bias`] because they are
/// the compiler's signed-word-to-double idiom, and the `dVar19` limit is
/// traced as the value that the two seed queries update.
pub unsafe fn d_bc_check_ground_angle(
    origin: usize,
    out_value: usize,
    out_tile: usize,
    layer: u32,
    mask: u32,
    mode: u8,
    kind: usize,
    flag: u32,
) -> u32 {
    let m_vec3 = MVec3::at(origin);
    let x = m_vec3.x();
    let y = m_vec3.y();
    let z = m_vec3.z();
    let zero = read_f32(W91_F_ZERO);
    let mut limit = y - read_f32(W109_F_256);
    let mut found = false;
    let mut hit_height = zero;
    let mut tile_out = 0u16;
    let mode_s8 = mode as i8 as i32;
    let mut point = crate::platform::GuestLocal::new([x, y, z]);
    let mut probe_height = crate::platform::GuestLocal::<f32>::new(0.0f32);
    let mut probe_tile = crate::platform::GuestLocal::<u16>::new(0u16);
    // observed 0x800758bc..0x800758e8: passes all 6 args (r3..r8) to 0x800DAA10.
    let seeded = platform::call6(
        W109_CALL_800DAA10,
        point.as_mut_ptr() as u32,
        probe_height.as_mut_ptr() as u32,
        probe_tile.as_mut_ptr() as u32,
        layer,
        mask,
        mode_s8 as u32,
    );
    if seeded != 0 {
        hit_height = *probe_height;
        limit = *probe_height;
        if kind != 0 {
            write_u32(kind, 2);
        }
        found = true;
        tile_out = *probe_tile;
    }
    if mode_s8 == -1 {
        let mut block = crate::platform::GuestLocal::new([x, y, zero, x, limit, zero]);
        let query = platform::call4(
            W109_CALL_800766F0,
            block.as_mut_ptr() as u32,
            probe_tile.as_mut_ptr() as u32,
            mask,
            layer,
        );
        if query != 0 {
            limit = block[4];
            hit_height = block[4];
            if kind != 0 {
                write_u32(kind, 1);
            }
            found = true;
            tile_out = *probe_tile;
        }
    }
    let scan_x = m_vec3.x();
    let x64 = scan_x as f64;
    let mut scan_y = m_vec3.y();
    // observed 0x800759d0 / 0x80075c10: loops while `limit <= scan_y`, stepping down by 8.0.
    while limit <= scan_y {
        let cell_bits = call_f64_f64_u32(
            W109_CALL_80070BA0,
            x64,
            scan_y as f64,
            layer,
        );
        let depth_bits = call_f64_f64_u32(
            W109_CALL_80070BF0,
            x64,
            scan_y as f64,
            layer,
        );
        let blocked = flag == 1 && (cell_bits & 0x8000) != 0;
        let grid_word = ((-scan_y) as i32 as u32) & 0x0000_fff0;
        if mode_s8 == -1 || mode_s8 == ((depth_bits >> 0x10) & 0xff) as i32 {
            if cell_bits & 0x20 != 0 {
                let scale = read_f32(W91_F_FIXED_ONE);
                let index = (depth_bits & 0xff) as usize * 8;
                let world_x = (((scale * m_vec3.x()) as i32 as u32) & 0xffff) as i32;
                let slope_x = (scale * crate::game::layouts::GlbW109TblSlopeAAt802ef3f0::at(W109_TBL_SLOPE_A as usize).unk_0(index)) as i32;
                let slope = crate::game::layouts::GlbW109TblSlopeAAt802ef3f0::at(W109_TBL_SLOPE_A as usize).unk_4(index);
                let value = (slope_x as f32) + ((world_x as f32) * slope);
                let height = -((grid_word as f32) + ((value as i32) as f32) / scale);
                if !blocked || !(m_vec3.y() < (height - 4.0f32)) {
                    tile_out = crate::game::layouts::GlbW109TblTileAt802ef548::at(W109_TBL_TILE as usize).unk_0((depth_bits & 0xff) as usize);
                    if kind != 0 {
                        write_u32(kind, 0);
                    }
                    found = true;
                    hit_height = height;
                }
                break;
            }
            if cell_bits & 0x88899 != 0 {
                let class = call_f64_f64_u32(
                    W109_CALL_80070A40,
                    x64,
                    scan_y as f64,
                    layer,
                );
                if class == 0 {
                    let word = ((((-scan_y) as i32 as u32) & 0xfff8).wrapping_neg()) as i32;
                    let height = word as f32;
                    if !blocked || !(m_vec3.y() < (height - 4.0f32)) {
                        tile_out = 0;
                        if kind != 0 {
                            write_u32(kind, 0);
                        }
                        found = true;
                        hit_height = height;
                    }
                } else if class == 2 {
                    let word = (grid_word.wrapping_neg()) as i32;
                    let height = word as f32;
                    if !blocked || !(m_vec3.y() < (height - 4.0f32)) {
                        tile_out = 0;
                        if kind != 0 {
                            write_u32(kind, 0);
                        }
                        found = true;
                        hit_height = height;
                    }
                }
                if found {
                    break;
                }
            }
        }
        scan_y -= 8.0f32;
    }
    if found {
        if out_value != 0 {
            write_f32(out_value, hit_height);
        }
        if out_tile != 0 {
            write_u16(out_tile, tile_out);
        }
        1
    } else {
        0
    }
}
}

pub use from_player::*;

/// The functions that came from `src/game/player.rs`.
mod from_player {
    use crate::game::layouts::{DActor, DBaseActor, DBc, DBcStageFieldsS, MVec2, MVec3, SBcSensorS};
    use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8006CF40 - constructor of the embedded record
// ---------------------------------------------------------------------------

/// Constructs the record in place and returns it.
///
/// # Original
/// - Ghidra: `FUN_8006cf40` at `0x8006CF40` (88 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cf40_FUN_8006cf40.c`
/// - observed: 20-byte prologue at `0x8006CF40`, one epilogue, `blr` at
///   `0x8006CF94`; real extent `0x58` = 88 bytes, matching the tsv.
///
/// # Arguments
/// - `this`: storage for the record. The actor constructor calls this with
///   `actor + 0x1EC`, and the next sub-object starts at `+0x2DC`, so the
///   record is `0xF0` bytes.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// - Installs the vtable `0x8030F3D0` at `+0x00`.
/// - Runs the field initialiser [`d_bc_init`].
/// - Clears `+0x50`, sets `+0xE5 = 1`, `+0xEC = 0` and points `+0xE8` at its
///   own `+0xEC` byte (the filler vector used until
///   [`d_bc_set`] rebinds it to the owner).
///
/// # Safety
/// `this` must be at least `0xF0` writable bytes and `+0x00` must accept the
/// vtable word.
///
/// # Confidence
/// high - every store and both immediates are literal.
pub unsafe fn d_bc_construct(this: usize) -> usize {
    platform::write_u32(this + DBc::OFFSET_VPTR, W214C_VTABLE_8030F3D0);
    d_bc_init(this);
    crate::game::layouts::DBc::at(this as usize).set_unk_50(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_e5(1);
    crate::game::layouts::DBc::at(this as usize).set_unk_ec(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_e8((this + DBc::OFFSET_UNK_EC) as u32);
    this
}

// ---------------------------------------------------------------------------
// 0x8006CFA0 - vtable slot +0x08 (conditional free)
// ---------------------------------------------------------------------------

/// Frees `this` when it is non-null and `mode` is positive, then returns it.
///
/// # Original
/// - Ghidra: `FUN_8006cfa0` at `0x8006CFA0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cfa0_FUN_8006cfa0.c`
/// - observed: 16-byte prologue at `0x8006CFA0`, `blr` at `0x8006CFDC`; real
///   extent `0x3C` = 60 bytes. The tsv's 64 is the aligned slot up to
///   `0x8006CFE0`; the four trailing bytes are padding.
///
/// # Arguments
/// - `this`: object, or `0`.
/// - `mode`: signed delete flag; the image tests `0 < mode`.
///
/// # Returns
/// `this`, unchanged (dangling after a free, exactly as in the image).
///
/// # Side effects
/// For `this != 0 && mode > 0`, one `0x802B9280(this)` call - the archive
/// heap free (`crate::resource::archive::arc_heap_free_object`).
///
/// # Safety
/// `this` must be `0` or a block owned by that heap; the result must not be
/// dereferenced after a `mode > 0` call.
///
/// # Confidence
/// high - the null test, the `0 < mode` test, the callee and the returned
/// register are literal. `// inferred:` the slot is the class's delete entry
/// because `0x8030F3D0 + 0x08` holds exactly this address, the position every
/// sibling vtable gives its destructor.
pub unsafe fn d_bc_destruct(this: usize, mode: i32) -> usize {
    if this != 0 && mode > 0 {
        crate::resource::archive::arc_heap_free_object(this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8006CFE0 - field initialiser (two prologued halves)
// ---------------------------------------------------------------------------

/// Clears and seeds every scalar field of the record, then zeroes the three
/// floats at `+0x20`.
///
/// # Original
/// - Ghidra: `FUN_8006cfe0` at `0x8006CFE0` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006cfe0_FUN_8006cfe0.c`
/// - observed: the tsv's 172 is `0x8006CFE0..0x8006D088`. The body is two
///   prologued halves: `0x8006CFE0..0x8006CFFC` (seven stores, no frame) ends
///   with `b 0x8006D000`, and `0x8006D000` opens a fresh 16-byte frame that
///   returns to the original caller. A full branch scan of `.text` finds that
///   the `b` at `0x8006CFC` is the *only* reference to `0x8006D000`, so the
///   two halves form one entry point whose second half Ghidra never split
///   into its own `functions.tsv` row. There is no call or branch into
///   `0x8006D000` from anywhere else.
///
/// # Arguments
/// - `this`: record being initialised; at least `0xEC` bytes.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - First half: `+0x08`, `+0x0C`, `+0x10` = 0 and the two layer indices
///   `+0x98`/`+0x99` = `0xFF`.
/// - Second half (at `0x8006D000`): `+0x88 = 0`; the pair
///   `{+0xBD = 10, +0xBE = 0x09FB}` and `{+0xC0 = 10, +0xC2 = 0xF605}`;
///   `+0xC8 = 0`; `+0xE2 = 2`; the bytes `+0xA4`, `+0xAC`, `+0xB8`, `+0xB9`
///   = 0; `0x8006D440(this)`; then `+0x20`, `+0x24`, `+0x28` = `0.0f`.
///
/// # Safety
/// `this` must be writable up to `+0xEC` and the two `0x802EF5xx` halfwords
/// must be readable image data.
///
/// # Confidence
/// high - the stores, the two `lha`/`sth` constant pairs (values dumped from
/// `main.elf`), the callee and the `0.0f` source word are all literal. The
/// `b 0x8006D000` tail merge is documented above rather than guessed.
pub unsafe fn d_bc_init(this: usize) {
    // ---- first half, 0x8006CFE0 ----
    crate::game::layouts::DBc::at(this as usize).set_unk_8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_c(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_10(0);
    DBc::at(this).set_unk_98(0xFF);
    crate::game::layouts::DBc::at(this as usize).set_unk_99(0xFF);

    // ---- second half, 0x8006D000 (tail-branch target) ----
    crate::game::layouts::DBc::at(this as usize).set_unk_88(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_bd(10);
    // observed: `lha` of 0x802EF55C, then `sth` - the sign extension is
    // truncated again, so the raw halfword is what lands in the record.
    crate::game::layouts::DBc::at(this as usize).set_unk_be(platform::read_u16(W214C_ANGLE_802EF55C));
    crate::game::layouts::DBc::at(this as usize).set_unk_c0(10);
    crate::game::layouts::DBc::at(this as usize).set_unk_c2(platform::read_u16(W214C_ANGLE_802EF584));
    crate::game::layouts::DBc::at(this as usize).set_unk_c8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_e2(2);
    crate::game::layouts::DBc::at(this as usize).set_unk_a4(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_ac(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_b8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_b9(0);
    platform::call1(W214C_FN_8006_D440, this as u32);
    let zero = read_f32(W214C_F32_ZERO_8042BC40);
    crate::game::layouts::DBc::at(this as usize).set_unk_20(zero);
    crate::game::layouts::DBc::at(this as usize).set_unk_24(zero);
    crate::game::layouts::DBc::at(this as usize).set_unk_28(zero);
}

// ---------------------------------------------------------------------------
// 0x8006D090 - bind the record to an owner actor
// ---------------------------------------------------------------------------

/// Stores the four constructor-style words and the three owner-relative
/// pointers, plus the owner's "layer" byte.
///
/// # Original
/// - Ghidra: `FUN_8006d090` at `0x8006D090` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d090_FUN_8006d090.c`
/// - observed: 16-byte prologue at `0x8006D090`, `blr` at `0x8006D11C`; real
///   extent `0x8C` = 140 bytes. The tsv's 144 is the aligned slot up to the
///   next entry at `0x8006D120`; the four trailing bytes are padding.
///
/// # Arguments
/// - `this`: the record (the caller passes `actor + 0x1EC`).
/// - `owner`: the actor to bind to, or `0`.
/// - `param_3`, `param_4`, `param_5`: stored verbatim at `+0x08`, `+0x0C`,
///   `+0x10`; the three call sites in `0x8002747x` pass three members of the
///   table at `0x802EE450` (the motion/animation sub-records).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// - `+0x04 = owner`, `+0x08..+0x10` = the three words, `+0xE8 = this + 0xEC`.
/// - When `owner != 0`: `+0x14 = owner + 0xAC`, `+0x18 = owner + 0xB8`,
///   `+0x1C = owner + 0xE8`; then `owner->vtable[0x6C](owner)` is called and
///   the first byte of its result is copied to `+0x98`; finally
///   `+0xE8 = owner + 0x38F`.
///
/// # Safety
/// `this` must be writable up to `+0xEC`; when `owner` is non-zero it must be
/// a live actor whose `+0x60` holds a vtable and whose slot `+0x6C` returns a
/// readable byte pointer.
///
/// # Confidence
/// high - every offset, the null test and the vtable slot are literal.
/// `// inferred:` `+0x14`/`+0x18` are the owner's position and angle triplets
/// and `+0x38F` the owner's player byte, from the offsets the actor cluster
/// uses elsewhere; the byte fetched through `vtable + 0x6C` is only known to
/// be a byte.
pub unsafe fn d_bc_set(this: usize, owner: usize, param_3: u32, param_4: u32, param_5: u32) {
    crate::game::layouts::DBc::at(this as usize).set_unk_4(owner as u32);
    crate::game::layouts::DBc::at(this as usize).set_unk_8(param_3);
    crate::game::layouts::DBc::at(this as usize).set_unk_c(param_4);
    crate::game::layouts::DBc::at(this as usize).set_unk_10(param_5);
    crate::game::layouts::DBc::at(this as usize).set_unk_e8((this + DBc::OFFSET_UNK_EC) as u32);
    if owner != 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_14((owner + DBaseActor::OFFSET_POS) as u32);
        crate::game::layouts::DBc::at(this as usize).set_unk_18((owner + DBaseActor::OFFSET_PREV_POS) as u32);
        crate::game::layouts::DBc::at(this as usize).set_unk_1c((owner + DBaseActor::OFFSET_SPEED) as u32);
        // observed: `lwz r12,0x60(r4)` / `lwz r12,0x6C(r12)` / `mtspr CTR` /
        // `bcctr` with `r3 = owner`, then `lbz r3,0(r3)`.
        let vtable = platform::read_u32(owner + DActor::OFFSET_VPTR) as usize;
        let method = platform::read_u32(vtable + 0x6C) as usize;
        let source = platform::call1(method, owner as u32) as usize;
        DBc::at(this).set_unk_98(platform::read_u8(source));
        crate::game::layouts::DBc::at(this as usize).set_unk_e8((owner + DActor::OFFSET_LAYER) as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x8006D120 - step a float toward a limit by 8.0
// ---------------------------------------------------------------------------

/// Advances `*value` by `8.0` toward `limit` and reports whether it is there.
///
/// # Original
/// - Ghidra: `FUN_8006d120` at `0x8006D120` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d120_FUN_8006d120.c`
/// - observed: no prologue; `blr` at `0x8006D134` and a second one at
///   `0x8006D154`; real extent `0x38` = 56 bytes, matching the tsv. The
///   `fcmpo`/`cror 2,1,2` pair at `0x8006D124`/`0x8006D128` is the compiler's
///   "ordered `>=`" fold (the raw disassembler prints `cror` as `xl449`).
///
/// # Arguments
/// - `limit`: the target value, passed in `f1` (a `double`).
/// - `value`: pointer to the `f32` being moved.
///
/// # Returns
/// `1` when `*value >= limit` on entry (nothing is written); `0` after a step.
///
/// # Side effects
/// Either nothing, or `*value = min(*value + 8.0, limit)` in single precision.
///
/// # Safety
/// `value` must point to a writable `f32`.
///
/// # Confidence
/// high - every compare, the `8.0f` source word (`0x8042BC44`), both stores and
/// both return values are literal. NaN takes the stepping path and never the
/// clamp, exactly like the ordered compares in the image.
pub unsafe fn d_bc_check_many_point(limit: f64, value: *mut f32) -> u32 {
    let current = platform::read_f32(value as usize);
    if current as f64 >= limit {
        return 1;
    }
    let mut stepped = current + read_f32(W214C_F32_EIGHT_8042BC44);
    platform::write_f32(value as usize, stepped);
    if stepped as f64 > limit {
        stepped = limit as f32;
        platform::write_f32(value as usize, stepped);
    }
    0
}

// ---------------------------------------------------------------------------
// 0x8006D160 - bit 1 of a word
// ---------------------------------------------------------------------------

/// Returns bit 1 of `value` (`(value >> 1) & 1`).
///
/// # Original
/// - Ghidra: `FUN_8006d160` at `0x8006D160` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d160_FUN_8006d160.c`
/// - observed: `rlwinm r3,r3,31,31,31` / `blr`; the raw word is `0x5463FFFE`,
///   i.e. rotate left by 31 and keep bit 31, which is exactly `>> 1 & 1`.
///   Real extent 8 bytes, matching the tsv.
///
/// # Arguments
/// - `value`: the word to test; only bit 1 is read.
///
/// # Returns
/// `0` or `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None.
///
/// # Confidence
/// high - the raw word decodes to the rotate/mask pair and nothing else.
pub unsafe fn d_bc_is_bg_coin(value: u32) -> u32 {
    value >> 1 & 1
}

// ---------------------------------------------------------------------------
// 0x8006D170 - effect dispatch for the record
// ---------------------------------------------------------------------------

/// A player touches a coin tile: collects it (coin, score, effect and sound),
/// depending on the two flag bits.
///
/// # Original
/// - Ghidra: `FUN_8006d170` at `0x8006D170` (576 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d170_FUN_8006d170.c`
/// - observed: 16-byte frame plus the outlined `bl 0x802DCD6C` register save
///   (`r25..r31` live through the call - the artefact the wave-103 notes call
///   out), epilogue `bl 0x802DCDB8` and `blr` at `0x8006D3AC`; real extent
///   `0x240` = 576 bytes, matching the tsv.
///
/// # Arguments
/// - `this`: the record; `+0x98`/`+0x99` are read by `0x80070530` and the
///   byte at `+0xEC` is the tile value the flag-`0x40000` path writes.
/// - `param_2`: the first cell probe's word (`0x80070BA0` at the point); only
///   bit 1 is tested, and the caller at `0x8006E098` branches here when it is
///   set.
/// - `param_3`: the second cell probe's word (`0x80070BF0`); only the low byte
///   is used, `2` returns early and `4` selects the blue sparkle variant.
/// - `param_4`: flag word; `0x40000` selects the sparkle/sound path, `0x20000`
///   the mirror path.
/// - `point`: world-space cell point (`float[3]`); the caller offsets the
///   actor position at `+0x14` before probing, and `point[1]` is also the
///   height handed to `0x80070530`.
/// - `param_6`: when non-zero the sparkle path also re-writes the BG tile.
///
/// # Returns
/// `1` when a path was taken (including the `kind == 2` early-out), `0` when
/// the record has no layer (`0x80070530` returned `-1`), when bit 1 of
/// `param_2` is clear, or when neither flag bit is set.
///
/// # Side effects
/// - `0x40000` path: copies `point` to a 12-byte local, calls
///   `0x80060250(slot)` then `0x80060690(100, slot)`, removes the sparkle at
///   the copy (`0x80094390` for kind `4`, else `0x80094370`), builds
///   `{x + 8, y - 8, 0}` from the cell-snapped coordinates, projects it with
///   `0x8006A4B0`, and queues sound `0x237` through `0x80198C30` with
///   `0x80069530(slot)`. With `param_6 != 0` it also publishes the cell
///   through `0x80077860`.
/// - `0x20000` path: builds the 10-byte record
///   `{x & 0xFFF0, (-y) & 0xFFF0, kind, slot}` and calls `0x80088B30`.
///
/// # Safety
/// `point` must be a readable `float[3]`; `this` must be the live record; the
/// sound manager, tile object and effect system must be initialised.
///
/// # Confidence
/// high for the control flow, the flag tests, the cell masks and the callee
/// argument registers (all literal). medium for the two coordinate idioms:
/// the `extsh` + `0x43300000`/`2^52 + 2^31` (`0x8042BC48`) sequences are the
/// compiler's signed int-to-float conversion, so
/// `((int)point & 0xFFF0) as i16 as f32` is what they compute; Rust's `as i32`
/// saturates where `fctiwz` would return `0x80000000`, which differs only for
/// out-of-range inputs. `// inferred:` the four `local_*` names are the
/// stack slots the export prints, `+0xEC` is the record's game-layer byte and
/// the `0x237` value is a sound id.
pub unsafe fn d_bc_get_bg_coin(
    this: usize,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    point: usize,
    param_6: u32,
) -> u32 {
    let m_vec3 = MVec3::at(point);
    // observed: `lfs f1,0x4(r7)` is loaded before the outlined save, so the
    // height reaches 0x80070530 as the double first argument.
    let index = crate::platform::in_frame(0x8007_0530, || crate::game::stage::d_bc_get_plr_no(m_vec3.y() as f64, this));
    // observed: `extsb r0,r28` then `cmpi r0,-1`; 0x80070530 already returns a
    // sign-extended byte.
    if index as i8 == -1 {
        return 0;
    }
    if d_bc_is_bg_coin(param_2) == 0 {
        return 0;
    }
    let slot = (index as i8 as i32) as u32;

    if param_4 & 0x0004_0000 != 0 {
        let kind = param_3 & 0xFF;
        if kind == 2 {
            return 1;
        }

        // observed: the point is copied to a 12-byte local before the two
        // sound calls and handed to the sparkle remover by address.
        let mut copy = crate::platform::GuestLocal::new([
            m_vec3.x().to_bits(),
            m_vec3.y().to_bits(),
            m_vec3.z().to_bits(),
        ]);
        platform::call1(0x8006_0250, slot);
        platform::call2(0x8006_0690, 100, slot);
        if kind == 4 {
            platform::call1(0x8009_4390, copy.as_mut_ptr() as u32);
        } else {
            platform::call1(0x8009_4370, copy.as_mut_ptr() as u32);
        }

        // observed: the signed `fctiwz`/`extsh`/`0x43300000` pair converts the
        // masked cell coordinate; `fadds`/`fsubs` apply the half-cell offset.
        let x = (((m_vec3.x() as i32 as u32) & 0xFFF0) as i16) as f32;
        let y = (((m_vec3.y() as i32 as u32) & 0xFFF0) as i16) as f32;
        let eight = read_f32(W214C_F32_EIGHT_8042BC44);
        let source = crate::platform::GuestLocal::new([
            eight + x,
            y - eight,
            read_f32(W214C_F32_ZERO_8042BC40),
        ]);
        // observed 0x8006d2b0..0x8006d2d8: 0x80069530 runs before 0x8006a4b0.
        let effect = platform::call1(0x8006_9530, slot);
        let sound = platform::read_u32(W214C_SDA_SOUND_80429D60);
        let mut projected = crate::platform::GuestLocal::new([0u32; 2]);
        platform::call2(0x8006_A4B0, projected.as_mut_ptr() as u32, source.as_ptr() as u32);
        platform::call4(
            0x8019_8C30,
            sound,
            0x237,
            projected.as_mut_ptr() as u32,
            effect,
        );

        if param_6 != 0 {
            // observed: `fneg` then `fctiwz` then `rlwinm ...,0,16,27`.
            let x_cell = (m_vec3.x() as i32 as u32) & 0xFFF0;
            let y_cell = ((-m_vec3.y()) as i32 as u32) & 0xFFF0;
            platform::call5(
                0x8007_7860,
                platform::read_u32(W214C_SDA_TILE_80429DD0),
                x_cell,
                y_cell,
                crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
                0,
            );
        }
        return 1;
    }

    if param_4 & 0x0002_0000 != 0 {
        let kind = param_3 & 0xFF;
        if kind == 2 {
            return 1;
        }
        // observed 0x8006d344..0x8006d388: `r3 = *(r13 - 0x5868)` (0x80429E18),
        // `r4 = &record`, then `bl 0x80088b30`.
        let mut record = crate::platform::GuestLocal::new([0u8; 12]);
        let base = record.as_mut_ptr() as usize;
        platform::write_u32(base, (m_vec3.x() as i32 as u32) & 0xFFF0);
        crate::game::layouts::RecDBcGetBgCoinBase::at(base as usize).set_unk_4( ((-m_vec3.y()) as i32 as u32) & 0xFFF0);
        crate::game::layouts::RecDBcGetBgCoinBase::at(base as usize).set_unk_8( kind as u8);
        crate::game::layouts::RecDBcGetBgCoinBase::at(base as usize).set_unk_9( index as u8);
        platform::call2(0x8008_8B30, platform::read_u32(0x8042_9E18), base as u32);
        return 1;
    }

    0
}

// ---------------------------------------------------------------------------
// 0x8006D3B0 - single-cell tile write for the record
// ---------------------------------------------------------------------------

/// Writes one cell of the record's own layer when both cell probes agree.
///
/// # Original
/// - Ghidra: `FUN_8006d3b0` at `0x8006D3B0` (136 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d3b0_FUN_8006d3b0.c`
/// - observed: 32-byte frame at `0x8006D3B0`, single `blr` at `0x8006D434`;
///   real extent `0x88` = 136 bytes, matching the tsv.
///
/// # Arguments
/// - `this`: the record; the byte at `+0xEC` is the tile value.
/// - `param_2`: the first cell probe's word (`0x80070BA0`); the write only
///   runs when the probe returned `0` (the caller at `0x8006E0B8` takes this
///   arm when bit 1 of that word is clear).
/// - `param_3`: the second cell probe's word (`0x80070BF0`), accepted when
///   `(u8)(probe - 0x28) < 3`, i.e. `0x28..=0x2A` modulo 256.
/// - `param_4`: flag word; bit `0x80000` must be set.
/// - `point`: `float[3]`; `point[0]` and `-point[1]` become the cell.
///
/// # Returns
/// `1` when the cell was written, `0` when any guard failed.
///
/// # Side effects
/// One `0x80078250(tile_object, kind & 0xFF, x & 0xFFF0, (-y) & 0xFFF0,
/// this[0xEC])` call.
///
/// # Safety
/// `point` must be a readable `float[3]` and `this` the live record; the tile
/// object at `0x80429DD0` must be initialised.
///
/// # Confidence
/// high - the three guard tests, the wraparound `addi`/`rlwinm` range check,
/// both cell masks and the argument registers are literal. The role of
/// `param_2`/`param_3` as the two cell probes is read directly from the
/// `0x8006E0B8` caller, which fills both from `0x80070BA0`/`0x80070BF0`.
pub unsafe fn d_bc_set_waku_coin_appear(
    this: usize,
    param_2: u32,
    param_3: u32,
    param_4: u32,
    point: usize,
) -> u32 {
    let m_vec2 = MVec2::at(point);
    if param_2 != 0 {
        return 0;
    }
    let kind = param_3 & 0xFF;
    // observed: `addi r0,r4,0xD8` + `rlwinm ...,0,24,31` + `cmpli ...,2`.
    if (kind.wrapping_add(0xD8) & 0xFF) > 2 {
        return 0;
    }
    if param_4 & 0x0008_0000 == 0 {
        return 0;
    }
    let x_cell = (m_vec2.x() as i32 as u32) & 0xFFF0;
    let y_cell = ((-m_vec2.y()) as i32 as u32) & 0xFFF0;
    crate::game::stage::d_bg_entry_waku_coin(
        platform::read_u32(W214C_SDA_TILE_80429DD0) as usize,
        kind as i32,
        x_cell,
        y_cell,
        crate::game::layouts::DBc::at(this as usize).unk_ec() as u32,
    );
    1
}

// ---------------------------------------------------------------------------
// 0x8006D440 - clear the two hit bytes
// ---------------------------------------------------------------------------

/// Clears the node's per-kind hit byte and stamps the "highest kind" byte with
/// the `0xFF` sentinel.
///
/// `+0xE1` is the "largest kind seen" byte that [`d_bc_set_bg_damage_flag`] raises, so
/// `0xFF` means "nothing accepted yet"; `+0xE0` is the per-kind bit mask the
/// same body fills.
///
/// # Original
/// - Ghidra: `FUN_8006d440` at `0x8006_D440` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d440_FUN_8006d440.c`
/// - observed: `li r4,-1` / `li r0,0` / `stb r4,0xE1(r3)` / `stb r0,0xE0(r3)`
///   / `bclr 20,0` at `0x8006_D450`, i.e. the 20-byte table value is the whole
///   body.
///
/// # Arguments
/// - `node`: the step/animation node (`+0xE0`/`+0xE1` writable).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two byte stores.
///
/// # Safety
/// `node` must be writable at `+0xE0` and `+0xE1`.
///
/// # Confidence
/// high - two stores and a return.
pub unsafe fn d_bc_clear_damage(node: usize) {
    let bc = DBc::at(node);
    bc.set_unk_e1(0xff);
    bc.set_unk_e0(0x00);
}

// ---------------------------------------------------------------------------
// 0x8006D460 - merge one probe result into the node's hit mask
// ---------------------------------------------------------------------------

/// Closes one step for `index` and reports whether the probe accepted it.
///
/// The body probes the incoming point twice and then, in index order:
///
/// * `index == 0`: accepted when `0.0 > node[+0x2C]`;
/// * `index == 1`: accepted when `node[+0x2C] < 0.0`;
/// * `index == 2`: accepted unconditionally;
/// * `index in 4..=6`: a swept accept, see below;
/// * any other index: accepted unconditionally.
///
/// Indices `0..=2` additionally require `probe kind == index`. The swept arm
/// quantises `x` to the `0x10`-unit cell grid, adds `8.0`, and compares the
/// distance from the node position against a per-index span:
///
/// ```text
/// cell  = (i16)((i32)x & 0xFFF0)
/// edge  = 8.0 + (f32)cell
/// frac  = (f32)fmod(-y, 16.0)
/// span  = index 4: (16.0 - frac) * 0.25
///         index 5: 2.0 + (16.0 - frac) * 0.125
///         index 6: (16.0 - frac) * 0.125
/// pos0  = *(f32*)node[+0x14]
/// if |edge - pos0| < (span + |x - pos0|) - 1.0 {
///     if x - pos0 >= 0.0 { accepted = pos0 <= edge + span }
///     else               { accepted = pos0 <= edge - span }
/// }
/// ```
///
/// On acceptance it sets bit `index` of `node[+0xE0]` and raises `node[+0xE1]`
/// to `kind` when `kind` is larger; on rejection it ORs `0x80` into
/// `node[+0xE0]` when the probe mask intersects `0x802EF5E0[index]`.
///
/// # Original
/// - Ghidra: `FUN_8006d460` at `0x8006_D460` (616 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d460_FUN_8006d460.c`
/// - observed: the `bl 0x802DCD74` / `bl 0x802DCDC0` pair is the register-save
///   family, not a call; the export's `unaff_GQR0`/`ldexpf` blocks are dead
///   spills, and its `iVar4 = hi(r3:r4)` really means "`r3` is the node".
/// - observed: `0x80070BA0`/`0x80070BF0` supply `r29` (mask) and
///   `r30 = r3 & 0xFF` (kind); `rlwinm rc r0,r29,0,19,19` gates on `0x1000`.
/// - observed: the constant loads are `lfs -0x743C` (`8.0`), `lfd -0x7438`
///   (the `0x4330000080000000` magic), `lfd -0x7430` (`16.0`) and
///   `lfs -0x7428`/`-0x7424`/`-0x7420`/`-0x741C`/`-0x7418`/`-0x7440`.
/// - observed: `extsh r0,r0` at `0x8006D54C` sign-extends the low halfword of
///   `(i32)x & 0xFFF0`, and `xoris r0,r0,0x8000` completes the integer-to-double
///   conversion; `fsubs`/`fadds` then round the result to `f32`.
/// - observed: `bc 12,6` at `0x8006D4D8` tests `cr1` (set by the earlier
///   `cmpli cr1,r30,3`) for `kind == 3`, which the preceding `bge` has already
///   excluded: that test is unreachable and is omitted.
/// - observed: `slw r3,r3,r27` at `0x8006D64C` shifts `1` by the index, so the
///   index is expected below `32`.
///
/// # Arguments
/// - `node`: step node; `+0x14` is the position pointer, `+0x2C` the height,
///   `+0xE0`/`+0xE1` the hit bytes, `+0xEC` the layer byte.
/// - `index`: step index (`0..=6` in practice).
/// - `x`, `y`: world point (`f1`/`f2`).
///
/// # Returns
/// `1` when the step was accepted, `0` otherwise.
///
/// # Side effects
/// May write `node[+0xE0]`/`node[+0xE1]`; calls the two probes and the `fmod`
/// thunk.
///
/// # Safety
/// `node` must be live through `+0xEC`, its position pointer readable, and
/// `0x802EF5E0 + 4*index` readable.
///
/// # Confidence
/// medium - every mask, constant and store is literal and the register order is
/// recovered from the disassembly; the gameplay meaning of the four span
/// constants and of the `+0x2C` sign test is inferred from their use (the
/// constants are named by value).
pub unsafe fn d_bc_set_bg_damage_flag(node: usize, index: u32, x: f64, y: f64) -> u32 {
    let bc_view = DBc::at(node);
    let layer = bc_view.unk_ec() as u32;
    let mask = w214d_probe_D(W214D_PROBE_MASK_80070BA0, x, y, layer);
    let kind = w214d_probe_D(W214D_PROBE_KIND_80070BF0, x, y, bc_view.unk_ec() as u32) & 0xff;
    let zero = read_f32(W214D_F_ZERO_8042BC40);
    let height = bc_view.unk_2c();

    let mut accepted = false;
    if mask & 0x1000 != 0 {
        if kind < 3 {
            if kind == index {
                if kind == 2 {
                    accepted = true;
                } else if kind == 1 && height < zero {
                    accepted = true;
                // 0x8006D508 branches to rejection unless height is positive.
                } else if kind == 0 && height > zero {
                    accepted = true;
                }
            }
        } else if kind.wrapping_sub(4) <= 2 {
            let position = bc_view.unk_14() as usize;
            let pos0 = MVec2::at(position).x();
            // fsubs: the difference is rounded to single precision.
            let delta = (x - pos0 as f64) as f32;
            // extsh of the low halfword, then the integer-to-double magic.
            let cell = ((x as i32) & 0xfff0) as i16 as i32;
            // fadds of 8.0 and the converted cell index.
            let edge = read_f32(W214D_F_EIGHT_8042BC44) + cell as f32;
            // fmod(-y, 16.0) in double, then frsp.
            let fraction = w214d_fmod_D(
                W214D_FMOD_THUNK_802E8614,
                -y,
                read_f64_D(W214D_D_SIXTEEN_8042BC50),
            ) as f32;
            let span = if kind == 4 {
                (read_f32(W214D_F_SIXTEEN_8042BC58) - fraction) * read_f32(W214D_F_QUARTER_8042BC5C)
            } else if kind == 5 {
                read_f32(W214D_F_TWO_8042BC60)
                    + (read_f32(W214D_F_SIXTEEN_8042BC58) - fraction)
                        * read_f32(W214D_F_EIGHTH_8042BC64)
            } else {
                (read_f32(W214D_F_SIXTEEN_8042BC58) - fraction) * read_f32(W214D_F_EIGHTH_8042BC64)
            };
            let pos0 = MVec2::at(bc_view.unk_14() as usize).x();
            let reach = (span + delta.abs()) - read_f32(W214D_F_ONE_8042BC68);
            if (edge - pos0).abs() < reach {
                if delta >= 0.0 {
                    if pos0 <= edge + span {
                        accepted = true;
                    }
                // observed 0x8006D610 `cror 2,1,2` + `bc 4,2`: the delta<0 arm accepts
                // when `pos0 >= edge - span`.
                } else if pos0 >= edge - span {
                    accepted = true;
                }
            }
        } else {
            accepted = true;
        }
    }

    if accepted {
        let previous = crate::game::layouts::RecDBcSetBgDamageFlagNode::at(node as usize).unk_e1()
            as i32 as u32;
        let bits = (1u32.checked_shl(index & 63).unwrap_or(0) & 0xff) as u8;
        bc_view.set_unk_e0(bc_view.unk_e0() | bits);
        if previous < kind {
            bc_view.set_unk_e1(kind as u8);
        }
        1
    } else {
        let table =
            crate::game::layouts::GlbW214dHitTableAt802ef5e0::at(W214D_HIT_TABLE_802EF5E0 as usize)
                .unk_0(index as usize);
        if mask & table != 0 {
            bc_view.set_unk_e0(bc_view.unk_e0() | 0x80);
        }
        0
    }
}

// ---------------------------------------------------------------------------
// 0x8006D6D0 - add the node's layer byte and tag, then forward
// ---------------------------------------------------------------------------

/// Forwards one step to [`d_bc_check_break_unit_d770`] with the node's layer byte, the tag
/// [`W214D_TAG_80070530`] selects for `y`, and the linked-record byte
/// [`W214D_LINKED_BYTE_80070C80`] returns.
///
/// # Original
/// - Ghidra: `FUN_8006d6d0` at `0x8006_D6D0` (152 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d6d0_FUN_8006d6d0.c`
/// - observed: `mr r28,r3` / `mr r29,r4` / `mr r30,r5`, then `bl 0x80070530`
///   with `r3 = r28` and `f1 = f2`, `bl 0x80070C80` with `r3 = r28`, and the
///   forward with `r3 = r29`, `r4 = r30`, `r5 = lbz 0xEC(r28)`,
///   `r6 = extsb(tag)`, `r7 = u8(linked)`.
/// - observed: `extsb r6,r31` at `0x8006D734` (the PowerPC `extsb rA,rS` form
///   puts the destination in bits 11-15), which is why the tag reaches
///   [`d_bc_check_break_unit_d770`] as a sign-extended byte.
///
/// # Arguments
/// - `node`: step node (`+0x04`, `+0x98`, `+0x99`, `+0xEC`).
/// - `flags`: the caller's status word, forwarded as `r3`.
/// - `mode`: the step mode, forwarded as `r4`.
/// - `x`, `y`: world point (`f1`/`f2`).
///
/// # Returns
/// Whatever [`d_bc_check_break_unit_d770`] returns.
///
/// # Side effects
/// The probes and the record consumer behind [`d_bc_check_break_unit_d770`].
///
/// # Safety
/// `node` must be live at the four offsets and its linked record at
/// `[node+4]+0x38C`.
///
/// # Confidence
/// medium - the register shuffling is literal; the callee roles are documented
/// at their definitions.
pub unsafe fn d_bc_check_break_unit(node: usize, flags: u32, mode: u32, x: f64, y: f64) -> u32 {
    let tag = w214d_tag_D(W214D_TAG_80070530, y, node as u32);
    let linked = w214d_linked_byte_D(W214D_LINKED_BYTE_80070C80, node as u32);
    crate::platform::in_frame(0x8006_D770, || d_bc_check_break_unit_d770(
        flags,
        mode,
        x,
        y,
        DBc::at(node).unk_ec() as u32,
        (tag as i8) as u8,
        linked,
    ))
}

// ---------------------------------------------------------------------------
// 0x8006D770 - build the effect-placement record
// ---------------------------------------------------------------------------

/// Builds the 0x14-byte placement record for [`W214D_PLACE_EFFECT_80088970`]
/// and returns `1`, or `0` when the gate fails.
///
/// The gate is `flags & 0x4000`, then the probe mask must be non-zero, clear of
/// bit `0x0002` and clear of bit `0x2000`; the direction is then taken from the
/// `0x0010` (`1`), `0x0004` (`0`) and `0x0008` (`2`) bits in that order, and a
/// mask with none of them (`-1`) is rejected.
///
/// The record is `{ x: i32, y: i32, kind: u32, selector: u32, mode: u8,
/// direction: u8, linked: u8 }` where `x = (i32)x & 0xFFF0`,
/// `y = -((i32)(-y) & 0xFFF0)` and `kind` is the full `0x80070BF0` word.
///
/// # Original
/// - Ghidra: `FUN_8006d770` at `0x8006_D770` (300 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d770_FUN_8006d770.c`
/// - observed: `rlwinm rc r0,r3,0,17,17` gates on `0x4000`;
///   `cmpli cr0,31,r31,0` rejects a zero mask; `rlwinm` masks `0x2` and
///   `0x2000` reject; the direction chain is `0x10 -> 1`, `0x04 -> 0`,
///   `0x08 -> 2`, then `cmpi r4,-1` rejects.
/// - observed: `fctiwz f1,f30` / `fneg f0,f31` / `fctiwz f0,f0` produce the two
///   coordinates, `rlwinm rX,rX,0,16,27` masks `0xFFF0`, `neg r0,r0` negates the
///   second, and the three bytes are `stb r27,0x18(r1)` (`r4`),
///   `stb r29,0x19(r1)` (`r6`) and `stb r30,0x1A(r1)` (`r7`).
/// - observed: the `fs`/`fd` locals Ghidra reports (`local_48 = extraout_r4`)
///   are the register-save spill: the byte is really `r4`.
/// - observed: `lwz r3,0xFFFFA798(r13)` = `0x80429E18` supplies `r3`.
///
/// # Arguments
/// - `flags`: gate word (`0x4000`).
/// - `mode`: step mode, stored as the record's `+0x10` byte.
/// - `x`, `y`: world point (`f1`/`f2`).
/// - `layer`: probe layer byte.
/// - `direction`: sign-extended tag from `0x80070530`, stored at `+0x11`.
/// - `linked`: linked-record byte, stored at `+0x12`.
///
/// # Returns
/// `1` when the record was handed over, `0` on any gate.
///
/// # Side effects
/// Calls `0x80070BA0`, `0x80070BF0` and `0x80088970`.
///
/// # Safety
/// The two probes and the record consumer must be callable; the manager word
/// at [`W214D_CONTACT_80429E18`] must be live.
///
/// # Confidence
/// medium - every gate, mask and store is literal; the three record bytes are
/// named after the consumer's documented layout.
pub unsafe fn d_bc_check_break_unit_d770(
    flags: u32,
    mode: u32,
    x: f64,
    y: f64,
    layer: u32,
    direction: u8,
    linked: u8,
) -> u32 {
    if flags & 0x4000 == 0 {
        return 0;
    }
    let mask = w214d_probe_D(W214D_PROBE_MASK_80070BA0, x, y, layer);
    let kind = w214d_probe_D(W214D_PROBE_KIND_80070BF0, x, y, layer);
    if mask == 0 || mask & 0x0002 != 0 || mask & 0x2000 != 0 {
        return 0;
    }
    let mut selector = -1i32;
    if mask & 0x0010 != 0 {
        selector = 1;
    }
    if mask & 0x0004 != 0 {
        selector = 0;
    }
    if mask & 0x0008 != 0 {
        selector = 2;
    }
    if selector == -1 {
        return 0;
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 5]);
    let base = record.as_mut_ptr() as usize;
    platform::write_u32(base, ((x as i32) & 0xfff0) as u32);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_4( (-(((-y) as i32) & 0xfff0)) as u32);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_8( kind);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_c( selector as u32);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_10( mode as u8);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_11( direction);
    crate::game::layouts::RecDBcCheckBreakUnitD770Base::at(base as usize).set_unk_12( linked);

    platform::call2(
        W214D_PLACE_EFFECT_80088970,
        platform::read_u32(W214D_CONTACT_80429E18),
        base as u32,
    );
    1
}

// ---------------------------------------------------------------------------
// 0x8006D8A0 - one-point tile record
// ---------------------------------------------------------------------------

/// Builds the 0x10-byte tile record for [`W214D_SPAWN_TILE_800883E0`] and
/// returns `1`, or `0` when one of the three gates fails.
///
/// Gates: bit `0x0004` of the probe mask must be set, `(mode != 2)` must not
/// coincide with bit `0x2000`, and the caller's `flags` must carry bit
/// `0x0010_0000`. The record is `{ x: i32, y: i32, tile: u32, depth: u8,
/// placed: u8, class: u8, flag: u8 }` with `depth = mode`, `placed = 0`,
/// `class = (u8)0x80070530` and `flag = 0x80070C80(node)`.
///
/// # Original
/// - Ghidra: `FUN_8006d8a0` at `0x8006_D8A0` (272 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d8a0_FUN_8006d8a0.c`
/// - observed: `rlwinm rc r0,r31,0,29,29` gates `0x4`;
///   `cmpli cr0,29,r29,2` + `rlwinm rc r0,r31,0,18,18` (`0x2000`) implement the
///   second gate; `rlwinm rc r0,r28,0,11,11` gates `0x100000`.
/// - observed: the record bytes are `stb r29,0x14(r1)` (`mode` at `+0xC`),
///   `stb r0,0x15(r1)` with `li r0,0` (`+0xD`), `stb r30,0x16(r1)` (the
///   `0x80070530` tag at `+0xE`) and `stb r3,0x17(r1)` (the `0x80070C80`
///   result at `+0xF`).
/// - observed: the consumer's `r3` is loaded from `0xFFFFA798(r13)`
///   (`0x80429E18`) and its result is discarded.
///
/// # Arguments
/// - `node`: step node (`+0x14`, `+0x98`, `+0x99`, `+0xEC`).
/// - `flags`: gate word (`0x0010_0000`).
/// - `mode`: record depth byte; `2` relaxes the `0x2000` gate.
/// - `x`, `y`: world point (`f1`/`f2`).
///
/// # Returns
/// `1` when the record was handed over, `0` on any gate.
///
/// # Side effects
/// Calls `0x80070530`, both probes and `0x800883E0`.
///
/// # Safety
/// `node` must be live at the four offsets and the manager word at
/// [`W214D_CONTACT_80429E18`] must be live.
///
/// # Confidence
/// medium - the gates, the four record bytes and the discarded result are
/// literal; the byte roles follow the consumer's documented record.
pub unsafe fn d_bc_set_hatena_block_hit(node: usize, flags: u32, mode: u32, x: f64, y: f64) -> u32 {
    let layer = DBc::at(node).unk_ec() as u32;
    let tag = w214d_tag_D(W214D_TAG_80070530, y, node as u32);
    let mask = w214d_probe_D(W214D_PROBE_MASK_80070BA0, x, y, layer);
    let kind = w214d_probe_D(W214D_PROBE_KIND_80070BF0, x, y, layer);
    if mask & 0x0004 == 0 {
        return 0;
    }
    if mode != 2 && mask & 0x2000 != 0 {
        return 0;
    }
    if flags & 0x0010_0000 == 0 {
        return 0;
    }
    let linked = w214d_linked_byte_D(W214D_LINKED_BYTE_80070C80, node as u32);

    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    let base = record.as_mut_ptr() as usize;
    platform::write_u32(base, ((x as i32) & 0xfff0) as u32);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_4( (-(((-y) as i32) & 0xfff0)) as u32);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_8( kind);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_c( mode as u8);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_d( 0);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_e( tag as u8);
    crate::game::layouts::RecDBcSetHatenaBlockHitBase::at(base as usize).set_unk_f( linked);

    let _ = platform::call2(
        W214D_SPAWN_TILE_800883E0,
        platform::read_u32(W214D_CONTACT_80429E18),
        base as u32,
    );
    1
}

// ---------------------------------------------------------------------------
// 0x8006D9B0 - one-point tile record with a per-mode result word
// ---------------------------------------------------------------------------

/// Builds one tile record, hands it to [`W214D_SPAWN_TILE_800883E0`], and
/// returns a per-mode result word (`0` when the `0x0010` gate fails).
///
/// With `flags & 0x0080_0000` set the record's `placed` byte is `0` and the
/// result word comes from `0x802EF5F0[mode & 3]` when the consumer returns
/// non-zero, `0x802EF600[mode & 3]` otherwise. With that bit clear the body
/// needs `flags & 0x0040_0000`, writes `placed = 1`, ignores the consumer's
/// result and always returns `0x802EF5F0[mode & 3]`.
///
/// # Original
/// - Ghidra: `FUN_8006d9b0` at `0x8006_D9B0` (372 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006d9b0_FUN_8006d9b0.c`
/// - observed: `rlwinm rc r0,r30,0,27,27` gates `0x10`;
///   `rlwinm rc r0,r28,0,8,8` (`0x800000`) and `rlwinm rc r0,r28,0,9,9`
///   (`0x400000`) select the two arms; `li r6,0` initialises the result word.
/// - observed: the two records are the same 0x10-byte layout as
///   [`d_bc_set_hatena_block_hit`], with `+0xD` (`stb r0,0x15(r1)`) = `0` in the first arm and
///   `1` in the second (`li r0,1` at `0x8006DAC0`).
/// - observed: `rlwinm r0,r31,2,28,29` turns the mode into `(mode & 3) * 4`
///   before `lwzx` from `0x802EF5F0` / `0x802EF600`.
///
/// # Arguments
/// - `node`: step node (`+0x14`, `+0x98`, `+0x99`, `+0xEC`).
/// - `flags`: gate word (`0x0080_0000`, `0x0040_0000`).
/// - `mode`: record depth byte and the `(mode & 3)` table index.
/// - `x`, `y`: world point (`f1`/`f2`).
///
/// # Returns
/// The per-mode word, or `0` on a failed gate.
///
/// # Side effects
/// Calls `0x80070530`, both probes and `0x800883E0` once.
///
/// # Safety
/// As [`d_bc_set_hatena_block_hit`]; both tables must be readable for four words.
///
/// # Confidence
/// medium - the gates, the two `placed` values and both table reads are
/// literal; the meanings of the two result words are inferred from the caller
/// (`0x80070130` ORs them into its own flag word).
pub unsafe fn d_bc_set_break_block_hit(node: usize, flags: u32, mode: u32, x: f64, y: f64) -> u32 {
    let layer = DBc::at(node).unk_ec() as u32;
    let tag = w214d_tag_D(W214D_TAG_80070530, y, node as u32);
    let mask = w214d_probe_D(W214D_PROBE_MASK_80070BA0, x, y, layer);
    let kind = w214d_probe_D(W214D_PROBE_KIND_80070BF0, x, y, layer);
    if mask & 0x0010 == 0 {
        return 0;
    }
    let index = (mode & 3) as usize * 4;
    let manager = platform::read_u32(W214D_CONTACT_80429E18);

    if flags & 0x0080_0000 == 0 {
        if flags & 0x0040_0000 == 0 {
            return 0;
        }
        let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
        let base = record.as_mut_ptr() as usize;
        platform::write_u32(base, ((x as i32) & 0xfff0) as u32);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_4( (-(((-y) as i32) & 0xfff0)) as u32);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_8( kind);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_c( mode as u8);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_d( 1);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_e( tag as u8);
        crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_f(
            w214d_linked_byte_D(W214D_LINKED_BYTE_80070C80, node as u32),
        );
        let _ = platform::call2(W214D_SPAWN_TILE_800883E0, manager, base as u32);
        return crate::game::layouts::GlbW214dHitTableAt802ef5f0::at(W214D_HIT_TABLE_802EF5F0 as usize).unk_0(index);
    }

    let mut record = crate::platform::GuestLocal::new( [0u32; 4]);
    let base = record.as_mut_ptr() as usize;
    platform::write_u32(base, ((x as i32) & 0xfff0) as u32);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_4( (-(((-y) as i32) & 0xfff0)) as u32);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_8( kind);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_c( mode as u8);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_d( 0);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_e( tag as u8);
    crate::game::layouts::RecDBcSetBreakBlockHitBase::at(base as usize).set_unk_f(
        w214d_linked_byte_D(W214D_LINKED_BYTE_80070C80, node as u32),
    );
    let placed = platform::call2(W214D_SPAWN_TILE_800883E0, manager, base as u32);
    if placed == 0 {
        crate::game::layouts::GlbW214dHitTableAt802ef600::at(W214D_HIT_TABLE_802EF600 as usize).unk_0(index)
    } else {
        crate::game::layouts::GlbW214dHitTableAt802ef5f0::at(W214D_HIT_TABLE_802EF5F0 as usize).unk_0(index)
    }
}

// ---------------------------------------------------------------------------
// 0x8006DB30 - reset the animation node
// ---------------------------------------------------------------------------

/// Foot test of an actor against tiles and solid objects: stands it on the ground
/// and rewrites the collision flag words, which it returns.
///
/// The body is, in order:
///
/// 1. bail out when `node[+0x08]` is null;
/// 2. save `+0xA4` into `+0xA5`, set `+0xA4 = 0x10`, clear `+0xA0`,
///    `+0x90`, `+0x94`, `+0xDC` (`0.0f`) and bit `0x04` of `+0xE0`/`+0xBC`;
/// 3. `flags = 0x8006E720(node, *node[+0x08])`; when `flags & 0x6000 == 0`
///    set `+0xBD = 10`, `+0xBE = 0` (the `0x802EF55C` halfword), `+0xE2 = 2`
///    and dispatch on bit `0` of the movement word: clear -> [`d_bc_check_foot_one`],
///    set -> [`d_bc_check_foot_many`];
/// 4. when movement bit `0x04` is clear, run the `0x80355F08` member and OR
///    its non-zero result into `flags` (mask `0x0000_1FFF`);
/// 5. drop `0x80` from `+0xE0` when present;
/// 6. `+0xD8` (the blend weight) is `0.0` when `flags & 0x10000` is clear, is
///    moved toward `1.0` by `0.03`/`0.01` when `+0xA4 == 1` and movement bit
///    `0x10` is clear, and is set to `1.0` otherwise;
/// 7. clear `+0xE3`, merge `flags & 0x3FFE000` into the middle of `+0x88`,
///    set `+0xE3 = 1` when `*(f32*)node[+0x1C] < 0.0`, zero `+0x20`/`+0x24`/
///    `+0x28`, and finally run the member descriptor
///    `0x8030F288 + 12 * node[+0xA4]`.
///
/// # Original
/// - Ghidra: `FUN_8006db30` at `0x8006_DB30` (536 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006db30_FUN_8006db30.c`
/// - observed: `lwz r8,0x8(r3)` / `cmpi cr0,8,r8,0` is the null bail-out;
///   `lwz r29,0x0(r8)` at `0x8006DBA0` is the movement word, loaded after the
///   field resets.
/// - observed: `rlwinm rc r0,r3,0,17,18` gates `0x6000`; `lha r3,0x14(r3)` at
///   `0x8006DBC8` reads the halfword at `0x802EF55C` (value `0`);
///   `rlwinm rc r5,r29,0,31,31` then `cmpi r5,1` chooses between
///   `bl 0x8006DD50` and `bl 0x8006DE10`.
/// - observed: `bl 0x802DCBFC` with `r12 = 0x80355F08`, `r4 = r29` and
///   `f1 = 0.0f`; the result is merged with `rlwinm r31,r31,0,19,10`
///   (`& 0xFFE01FFF`).
/// - observed: `rlwinm r31,r31,0,6,18` keeps `0x3FFE000` and
///   `rlwinm r0,r3,0,19,5` keeps `0xFC001FFF` of `+0x88`, matching the
///   export's `& 0xfc001fff | uVar3`.
/// - observed: the second dispatch sets `r12 = 0x8030F288 + 12 * node[+0xA4]`
///   with `r4 = 0x8030F288` and leaves `f1` untouched, so it is modelled
///   without a float argument.
/// - observed: the export's `FUN_802dcbfc(param_1,&DAT_8030f288)` drops both
///   `r12` and the `f1` handling; the descriptor resolution is reproduced by
///   [`w214d_member_target_D`].
///
/// # Arguments
/// - `node`: animation node; `+0x08` is the parameter block (its first word is
///   the movement word), `+0x14` the position pointer, `+0x1C` the height
///   pointer and `+0x88`/`+0xA4`/`+0xD8`/`+0xE0..+0xE3` the state words.
///
/// # Returns
/// The merged `flags` word (the value of `r31`).
///
/// # Side effects
/// Writes about twenty node fields, runs `0x8006E720`, one swept builder, the
/// `0x80355F08` member, `0x8015F470` and the `0x8030F288` member.
///
/// # Safety
/// `node` and `*node[+0x08]` must be live at every offset used, and both
/// member descriptors must resolve to callable entry points.
///
/// # Confidence
/// medium - every field offset, mask and both dispatch descriptors are literal;
/// the two resolved members run outside this lane, and the `0x80355F08`
/// descriptor lives in BSS so its contents are not verifiable from the image
/// (`// unknown:`).
pub unsafe fn d_bc_check_foot(node: usize) -> u32 {
    let bc = DBc::at(node);
    let bc_stage_fields = DBcStageFieldsS::at(node);
    let block = bc.unk_8() as usize;
    if block == 0 {
        return 0;
    }

    bc_stage_fields.set_unk_a5(bc.unk_a4());
    bc.set_unk_a4(0x10);
    bc.set_unk_a0(0);
    bc.set_unk_e0(bc.unk_e0() & 0xfb);
    bc.set_unk_90(0);
    bc.set_unk_94(0);
    bc.set_unk_dc(read_f32(W214D_F_ZERO_8042BC40));
    bc.set_unk_bc(bc.unk_bc() & 0xfb);

    let movement = platform::read_u32(block);
    let mut flags = w214d_node_flags_D(W214D_NODE_FLAGS_8006E720, node as u32, movement);
    if flags & 0x6000 == 0 {
        bc.set_unk_bd(10);
        bc.set_unk_be(platform::read_u16(W214D_NODE_CONST_802EF55C));
        bc.set_unk_e2(2);
        // The original re-reads `node[+0x08]` (`lwz r4,0x8(r30)`) after `0x8006E720`.
        let block = bc.unk_8() as usize;
        if movement & 1 == 0 {
            flags = crate::platform::in_frame(0x8006_DD50, || d_bc_check_foot_one(node, block, movement));
        } else {
            flags = crate::platform::in_frame(0x8006_DE10, || d_bc_check_foot_many(node, block, movement));
        }
    }

    if movement & 0x04 == 0 {
        let extra = w214d_member_call_f64_D(
            W214D_NODE_DESC_80355F08,
            node as u32,
            movement,
            0.0,
        );
        if extra != 0 {
            flags = (flags & 0xffe0_1fff) | extra;
        }
    }

    let state = bc.unk_e0();
    if state & 0x80 != 0 {
        bc.set_unk_e0(state & 0x7b);
    }

    if flags & 0x0001_0000 == 0 {
        bc_stage_fields.set_unk_d8(read_f32(W214D_F_ZERO_8042BC40));
    } else if bc.unk_a4() == 1 && movement & 0x10 == 0 {
        // `rlwinm. r0,r29,0,26,26` / `beq`: 0x20 set steps by 0.03
        // (`0x8042BC6C`), clear by 0.01 (`0x8042BC70`).
        if movement & 0x20 != 0 {
            call_move_f32(
                node + DBcStageFieldsS::OFFSET_UNK_D8,
                read_f32(W214D_F_ONE_8042BC68),
                read_f32(W214D_F_THIRTY_8042BC6C),
            );
        } else {
            call_move_f32(
                node + DBcStageFieldsS::OFFSET_UNK_D8,
                read_f32(W214D_F_ONE_8042BC68),
                read_f32(W214D_F_HUNDREDTH_8042BC70),
            );
        }
    } else {
        bc_stage_fields.set_unk_d8(read_f32(W214D_F_ONE_8042BC68));
    }

    bc.set_unk_e3(0);
    flags &= 0x03ff_e000;
    let word = bc.unk_88();
    bc.set_unk_88((word & 0xfc00_1fff) | flags);
    if MVec3::at(bc.unk_1c() as usize).x() < read_f32(W214D_F_ZERO_8042BC40) {
        bc.set_unk_e3(1);
    }
    bc.set_unk_20(read_f32(W214D_F_ZERO_8042BC40));
    bc.set_unk_24(read_f32(W214D_F_ZERO_8042BC40));
    bc.set_unk_28(read_f32(W214D_F_ZERO_8042BC40));

    let mode = bc.unk_a4() as usize;
    let _ = w214d_member_call_D(
        W214D_NODE_MODE_TABLE_8030F288 + mode * 12,
        node as u32,
        W214D_NODE_MODE_TABLE_8030F288 as u32,
    );
    flags
}

// ---------------------------------------------------------------------------
// 0x8006DD50 - single span record
// ---------------------------------------------------------------------------

/// Builds one 0x10-byte swept record from `record[+4]`/`[+8]` and the fixed
/// `record[+0xC]`, runs **[`W214D_WALK_A_8006DFC0`]** once, resets the two probe
/// latches and runs **[`W214D_WALK_B_8006E490`]** once, returning the two
/// results OR-ed together with bit `0x0080_0000` cleared from the first.
///
/// The three words are fixed-point coordinates: `(i32)word as f32 / 4096.0`.
/// The record is therefore `{ ?, x: i32, y: i32, z: i32 }` - `+0` is not read.
///
/// # Original
/// - Ghidra: `FUN_8006dd50` at `0x8006_DD50` (188 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006dd50_FUN_8006dd50.c`
/// - observed: `lwz r7,0x8(r4)` / `lwz r0,0x4(r4)` are the two coordinates and
///   `xoris`/`lfd 0x4330000080000000`/`fsubs`/`fdivs 4096.0` is the fixed-point
///   conversion (`lfs r1,0xFFFF8BF4(r2)` = `0x8042BC74`).
/// - observed: `bl 0x8006DFC0` takes `r3 = node`, `r4 = mode`, `f1 = x`,
///   `f2 = y`; `bl 0x8006E490` takes the same four after the `stfs`/`lfs`
///   round trip through `0x8(r1)`/`0xC(r1)`.
/// - observed: `sthe`-style `sth r0,0xFFFFA72A(r13)` / `sth r0,0xFFFFA728(r13)`
///   write `0xFFFF` to `0x80429DAA` / `0x80429DA8` between the two calls.
/// - observed: `rlwinm r31,r3,0,9,7` clears `0x800000` and `or r3,r31,r3`
///   merges the second result.
///
/// # Arguments
/// - `node`: animation node (`+0x14` position pointer, `+0xEC` layer).
/// - `record`: the three-word fixed-point record (`+0x04`, `+0x08`, `+0x0C`).
/// - `mode`: step mode, forwarded as `r4`.
///
/// # Returns
/// The merged walker bits.
///
/// # Side effects
/// Two walker calls and the two latch stores.
///
/// # Safety
/// `node` and `record` must be readable at the offsets above.
///
/// # Confidence
/// medium - the conversion, both calls and the mask merge are literal; the
/// meaning of `+0` (never read) and of the result bits is unknown.
pub unsafe fn d_bc_check_foot_one(node: usize, record: usize, mode: u32) -> u32 {
    let divisor = read_f32(W214D_F_4096_8042BC74);
    let x = (crate::game::layouts::RecDBcCheckFootOneRecord::at(record as usize).unk_4() as i32) as f32 / divisor;
    let y = (crate::game::layouts::RecDBcCheckFootOneRecord::at(record as usize).unk_8() as i32) as f32 / divisor;

    let first = w214d_walk_D(W214D_WALK_A_8006DFC0, node as u32, mode, x as f64, y as f64);
    platform::write_u16(W214D_LATCH_80429DAA, 0xffff);
    platform::write_u16(W214D_LATCH_80429DA8, 0xffff);
    let second = w214d_walk_D(W214D_WALK_B_8006E490, node as u32, mode, x as f64, y as f64);
    (first & 0xff7f_ffff) | second
}

// ---------------------------------------------------------------------------
// 0x8006DE10 - swept record between two fixed-point endpoints
// ---------------------------------------------------------------------------

/// Sweeps the segment between `record[+4]` and `record[+8]` at the fixed
/// coordinate `record[+0xC]` and returns the accumulated walker bits.
///
/// The two endpoint words are ordered with a *signed* compare (`cmp`), divided
/// by `4096.0` and used as the low/high bounds; [`W214D_CURSOR_STEP_8006D120`]
/// then advances a cursor from the low bound to the high bound in `0.125` steps.
/// The first pass runs `0x8006DFC0` at every step and clears `0x0100_0000` from
/// the total if any step lacked it; the two latches are then reset, and when the
/// total carries `0x0080_0000` the body clears that bit, lowers the low bound by
/// `1.0`, raises the high bound by `1.0` and runs a second pass with
/// `0x8006E490`.
///
/// # Original
/// - Ghidra: `FUN_8006de10` at `0x8006_DE10` (432 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006de10_FUN_8006de10.c`
/// - observed: `lwz r0,0xC(r4)` / `lwz r5,0x8(r4)` / `lwz r3,0x4(r4)` and
///   `cmp cr0,r3,r5` + `bc 4,0` choose which of `f30`/`f29` is the low bound.
/// - observed: `rlwinm rc r0,r3,0,7,7` tests `0x1000000` on every first-pass
///   result (`li r30,0` on a miss) and `rlwinm r31,r31,0,8,6` then clears it
///   from the total; `rlwinm rc r0,r31,0,8,8` tests `0x800000`,
///   `rlwinm r31,r31,0,9,7` clears it, and `fsubs f30`/`fadds f29` widen the
///   band by `1.0` (`lfs 0xFFFF8BE8(r2)` = `0x8042BC68`).
/// - observed: both loops call `0x8006D120(f1 = high, r3 = &low)` and repeat
///   while it returns `0`.
///
/// # Arguments
/// - `node`: animation node.
/// - `record`: `{ ?, x: i32, y: i32, z: i32 }` fixed-point record.
/// - `mode`: step mode.
///
/// # Returns
/// The accumulated walker bits.
///
/// # Safety
/// `node` and `record` must be readable, and both walkers plus the cursor step
/// must be callable.
///
/// # Confidence
/// medium - every bound, mask and loop exit is literal; the exact meaning of
/// `0x0100_0000` ("all steps hit") and `0x0080_0000` ("band widened") is
/// inferred from their use.
pub unsafe fn d_bc_check_foot_many(node: usize, record: usize, mode: u32) -> u32 {
    let divisor = read_f32(W214D_F_4096_8042BC74);
    let a_word = crate::game::layouts::RecDBcCheckFootManyRecord::at(record as usize).unk_4() as i32;
    let b_word = crate::game::layouts::RecDBcCheckFootManyRecord::at(record as usize).unk_8() as i32;
    let plane = (crate::game::layouts::RecDBcCheckFootManyRecord::at(record as usize).unk_c() as i32) as f32 / divisor;
    let a = a_word as f32 / divisor;
    let b = b_word as f32 / divisor;
    let (mut low, mut high) = if a_word < b_word { (a, b) } else { (b, a) };

    let mut result = 0u32;
    let mut cursor = low;
    let mut all_hit = true;
    loop {
        let bits = w214d_walk_D(
            W214D_WALK_A_8006DFC0,
            node as u32,
            mode,
            cursor as f64,
            plane as f64,
        );
        if bits & 0x0100_0000 == 0 {
            all_hit = false;
        }
        result |= bits;
        if w214d_cursor_step_D(W214D_CURSOR_STEP_8006D120, high as f64, &mut cursor) != 0 {
            break;
        }
    }
    if !all_hit {
        result &= 0xfeff_ffff;
    }

    platform::write_u16(W214D_LATCH_80429DAA, 0xffff);
    platform::write_u16(W214D_LATCH_80429DA8, 0xffff);

    if result & 0x0080_0000 != 0 {
        result &= 0xff7f_ffff;
        let one = read_f32(W214D_F_ONE_8042BC68);
        low -= one;
        high += one;
    }

    let mut cursor = low;
    loop {
        let bits = w214d_walk_D(
            W214D_WALK_B_8006E490,
            node as u32,
            mode,
            cursor as f64,
            plane as f64,
        );
        result |= bits;
        if w214d_cursor_step_D(W214D_CURSOR_STEP_8006D120, high as f64, &mut cursor) != 0 {
            break;
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8006DFC0 - move the actor by (dx, dy) and settle it against the grid
// ---------------------------------------------------------------------------

/// The full contact resolver: probe the tile at `position + (dx, dy)`, run the
/// four contact tests, adjust the vertical speed against the surface normal,
/// and return the resulting movement bits.
///
/// Order of operations, all literal from the disassembly:
/// 1. query both tile words at the target point, latch them into `+0x90`/
///    `+0x94` the first time (`+0x90 == 0`);
/// 2. `0x8006D160` then `0x8006D170` (first-contact handlers) abort with `0`;
/// 3. `0x8006D3B0` aborting with `0` returns `0`;
/// 4. `0x8006D6D0(x, y, this, flags, 3)` returning non-zero returns
///    `0x400000` (`0x402000` when `flags` bit `0x10000000` is clear);
/// 5. the `(4, 0x2000)` tile combination aborts;
/// 6. a slope tile (`0x20`) with surface class `10` and no `0x8000` bit clears
///    `0x20` and sets bit `0` (the "step onto the slope" rewrite);
/// 7. `0x8006D460(x, y, this, 2)` records the move;
/// 8. the solid-bit mask (`0x8899`, or `0x88899` when `flags` has `0x8000`)
///    must be present, and a slope (`0x20`) tile under the extended mask
///    aborts;
/// 9. `0x400 && flags & 0x2000` aborts, `0x14` sets `0x800000`, and
///    `0x10000 && 1` with surface class `8`/`10`/`12` sets `0x1000000`;
/// 10. `0x10 && flags & 0x800000 && flags & 0x10000000` aborts;
/// 11. the climb classifier `0x80070A40` selects the vertical-snap truncation
///     (`7` bits for result `0`, `15` for result `2`, neither for anything
///     else);
/// 12. when the tile is solid and the second word's byte 2 is not `3`, the
///     snap point `1.0 + floor32(-y)` decides whether the snap is cancelled
///     (only when all of `0x200000`, `0x4000` and `0x20000000` are clear);
/// 13. the `0x2000000` bit with `+0xE4 == 0` re-queries the whole-tile grid
///     (`x` truncated to 16, `y = int(floor16(-y) - 0.1)`) and aborts when the
///     tile is a slope whose class is neither `10` in the low byte nor `10` in
///     byte 2;
/// 14. `a & bound` sets `0x200000`;
/// 15. when `0x80070630(this, b)` accepts and `flags` lacks `0x80000000`, the
///     vertical speed is snapped by `-(floor(-y, keep) + y)`, clamped to
///     `[0, min(2.0, 1.0 - (+0x30))]` (unclamped when `+0x30 == 0`);
/// 16. `0x2000` is always set on the accepted path.
///
/// # Original
/// - Ghidra: `FUN_8006DFC0` at `0x8006DFC0` (1232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006dfc0_FUN_8006dfc0.c`
/// - Extent: prologue `stwu r1,-0x90` at `0x8006DFC0`, epilogue
///   `addi r1,r1,0x90` / `bclr` at `0x8006E48C`, so the real extent is
///   `0x8006DFC0..0x8006E490` = 1232 bytes, exactly `functions.tsv`.
/// - The export's `GQR0`/`ldexpf` blocks and its `in_f29/f30/f31` inputs are
///   artefacts of the three `psq_st` register saves; the corresponding Rust
///   values are named `dx`, `dy` and the locals below.
///
/// # Arguments
/// - `dx`, `dy`: the step to apply to the actor position (`f1`, `f2`).
/// - `this`: gameplay actor (`r3`).
/// - `flags`: caller flag word (`r4`), tested for `0x8000`, `0x2000`,
///   `0x800000`, `0x10000000` and `0x80000000`.
///
/// # Returns
/// The movement bit word described in the section header, or `0` when the move
/// is rejected.
///
/// # Side effects
/// Writes `+0x90`/`+0x94` (first contact), the vertical speed at
/// `[+0x14][1]`, and calls the six contact handlers.
///
/// # Safety
/// `this` must be a live actor with a readable `+0x14` position pointer, and
/// the tile tables behind `0x80070xxx` must be initialised.
///
/// # Confidence
/// high - every branch, mask and constant is read from the disassembly; the
/// only inferred parts are the *names* of the six callees.
pub unsafe fn d_bc_check_foot_dfc0(dx: f32, dy: f32, this: usize, flags: u32) -> u32 {
    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let x = MVec2::at(pos).x() + dx;
    let y = MVec2::at(pos).y() + dy;
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;

    let mut solid = call_2f1_E(FN_80070BA0_E, x, y, layer);
    let class = call_2f1_E(FN_80070BF0_E, x, y, layer);
    if solid == 0 && class == 0 {
        return 0;
    }
    if crate::game::layouts::DBc::at(this as usize).unk_90() == 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_90(solid);
        crate::game::layouts::DBc::at(this as usize).set_unk_94(class);
    }

    // `+8(r1)..+0x10(r1)` - the three-float point handed to the contact
    // handlers.
    let mut point = crate::platform::GuestLocal::new( [x, y, 0.0f32]);

    if platform::call1(FN_8006D160_E, solid) != 0 {
        platform::call6(
            FN_8006D170_E,
            this as u32,
            solid,
            class,
            flags,
            point.as_mut_ptr() as u32,
            1,
        );
        return 0;
    }
    if platform::call5(
        FN_8006D3B0_E,
        this as u32,
        solid,
        class,
        flags,
        point.as_mut_ptr() as u32,
    ) != 0
    {
        // observed 0x8006E0C0: `beq` continues on 0; non-zero returns 0.
        return 0;
    }
    if call_2f3_E(FN_8006D6D0_E, x, y, this as u32, flags, 3) != 0 {
        return if (flags & 0x1000_0000) != 0 {
            0x0040_0000
        } else {
            0x0040_2000
        };
    }
    if (solid & 0x04) != 0 && (solid & 0x2000) != 0 {
        return 0;
    }
    if (solid & 0x20) != 0 && (class & 0xFF) == 10 && (solid & 0x8000) == 0 {
        solid = (solid & !0x20) | 1;
    }

    call_2f2_E(FN_8006D460_E, x, y, this as u32, 2);

    let mut result = 0u32;
    let mask = if (flags & 0x8000) != 0 {
        0x0008_8899u32
    } else {
        0x8899u32
    };
    // observed: both mask variants keep `bound` set, so the `mask & bound`
    // test below never rejects - it is reproduced for fidelity.
    let bound = if (flags & 0x8000) != 0 {
        0x0008_8000u32
    } else {
        0x8000u32
    };

    if (solid & mask) == 0 {
        return 0;
    }
    if (mask & bound) != 0 && (solid & 0x20) != 0 {
        return 0;
    }
    if (solid & 0x400) != 0 && (flags & 0x2000) != 0 {
        return 0;
    }
    if (solid & 0x14) != 0 {
        result |= 0x0080_0000;
    }
    if (solid & 0x10000) != 0 && (solid & 1) != 0 {
        let surface = class & 0xFF;
        if surface == 8 || surface == 10 || surface == 12 {
            result |= 0x0100_0000;
        }
    }
    if (solid & 0x10) != 0 && (flags & 0x0080_0000) != 0 && (flags & 0x1000_0000) != 0 {
        return 0;
    }

    // `0x80070A40` decides the snap truncation: `7` bits for result 0, `15`
    // bits for result 2, and no snap at all otherwise.
    let mut truncation = 0x0Fu32;
    let mut snap = false;
    let climb = call_2f1_E(FN_80070A40_E, x, y, layer);
    if climb == 0 {
        truncation = 0x07;
        snap = true;
    } else if climb == 2 {
        truncation = 0x0F;
        snap = true;
    }

    let solid_bound = solid & bound;
    if solid_bound != 0 && ((class >> 16) & 0xFF) != 3 {
        let side = crate::game::layouts::DBc::at(this as usize).unk_18() as usize;
        // observed 0x8006E29C..0x8006E2BC: `rlwinm 16,27` (0xFFF0), `extsh`, a
        // signed conversion, plus the r2-0x7418 one; the block runs when
        // `-(side.y + dy)` is the greater.
        let grid_y = ((((-y) as i32) & 0xFFF0) as i16 as f32) + read_f32(F32_ONE_8042BC68_E);
        if -(crate::game::layouts::RecDBcCheckFootDfc0Side::at(side as usize).unk_4() + dy) > grid_y {
            let state = crate::game::layouts::DBc::at(this as usize).unk_88();
            if !((state & 0x0020_0000) != 0
                && (state & 0x4000) != 0
                && (state & 0x2000_0000) != 0)
            {
                snap = false;
            }
        }
    }
    if !snap {
        return result;
    }

    if (solid & 0x0200_0000) != 0 && crate::game::layouts::DBc::at(this as usize).unk_e4() == 0 {
        let tile_x = ((x as i32) & 0xFFF0) as u32;
        // observed 0x8006E330: the word is converted unsigned (no `xoris`).
        let shifted = (((-y) as i32 as u32) & !0x0F) as f32 - platform::read_f32(F32_TENTH_8042BC78_E);
        let tile_y = ((shifted as i32) & 0xFFF0) as u32;
        let classes = platform::call3(FN_80070C40_E, tile_x, tile_y, layer);
        let kinds = platform::call3(FN_80070C60_E, tile_x, tile_y, layer);
        if (classes & 0x20) != 0 && (kinds & 0xFF) != 10 && ((kinds >> 16) & 0xFF) != 10 {
            return 0;
        }
    }
    if solid_bound != 0 {
        result |= 0x0020_0000;
    }

    if platform::call2(FN_80070630_E, this as u32, class) != 0 && (flags & 0x8000_0000) == 0 {
        let kept = (((-y) as i32) & !(truncation as i32) & 0xFFFF) as f32;
        let mut step = -(kept + y);
        let vertical = crate::game::layouts::DBc::at(this as usize).unk_30();
        if vertical != read_f32(F32_ZERO_8042BC40_E) {
            let ceiling = (read_f32(F32_ONE_8042BC68_E) - vertical)
                .max(read_f32(F32_TWO_8042BC60_E));
            step = step.min(ceiling);
            step = step.max(read_f32(F32_ZERO_8042BC40_E));
        }
        MVec2::at(pos).set_y(MVec2::at(pos).y() + step);
    }
    result |= 0x2000;
    result
}

// ---------------------------------------------------------------------------
// 0x8006E490 - the shorter move/resolve variant
// ---------------------------------------------------------------------------

/// Probe `position + (x, y)` and resolve the contact, with the extra
/// "spawn the split-position effect" branch.
///
/// `0x800704D0` rejecting the point returns `0`. When the tile has `0x20000`,
/// the secondary vector's `y` is not positive and `flags` has `0x200000`, the
/// point is truncated to whole tiles (`x`, `-y`) and `0x80088CF0` spawns the
/// effect at it unless the second tile word's byte 2 is `8`.
///
/// The result is `0x800000` when `0x8006D8A0` reports a wall, or-ed with the
/// bits `0x8006D9B0` returns.
///
/// # Original
/// - Ghidra: `FUN_8006E490` at `0x8006E490` (400 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006e490_FUN_8006e490.c`
/// - Extent: prologue `stwu r1,-0x50` at `0x8006E490`, epilogue
///   `addi r1,r1,0x50` / `bclr` at `0x8006E61C`, so the real extent is
///   `0x8006E490..0x8006E620` = 400 bytes, exactly `functions.tsv`.
/// - The export's `GQR0`/`ldexpf` blocks are the two `psq_st` register saves.
///
/// # Arguments
/// - `x`, `y`: the step applied to the position (`f1`, `f2`).
/// - `this`: gameplay actor (`r3`).
/// - `flags`: caller flag word (`r4`), tested for `0x200000`.
///
/// # Returns
/// `0` when the point is rejected, otherwise the wall bits.
///
/// # Side effects
/// May spawn one position effect; the contact handlers write the actor state.
///
/// # Safety
/// `this` must be live and the tile tables readable.
///
/// # Confidence
/// high - the guard, the truncation and both call results are literal.
pub unsafe fn d_bc_check_foot_block(x: f32, y: f32, this: usize, flags: u32) -> u32 {
    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let px = MVec2::at(pos).x() + x;
    let py = MVec2::at(pos).y() + y;
    if call_2f0_E(FN_800704D0_E, px, py) == 0 {
        return 0;
    }
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let solid = call_2f1_E(FN_80070BA0_E, px, py, layer);
    let class = call_2f1_E(FN_80070BF0_E, px, py, layer);

    if (solid & 0x2_0000) != 0
        && MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_1c() as usize).y() <= 0.0
        && (flags & 0x0020_0000) != 0
        && ((class >> 16) & 0xFF) != 8
    {
        let effect_point = crate::platform::GuestLocal::new( [
            (((px as i32) & 0xFFF0) as f32),
            ((((-py) as i32) & 0xFFF0) as f32),
        ]);
        platform::call2(
            FN_80088CF0_E,
            platform::read_u32(DAT_80429E18_E),
            effect_point.as_ptr() as u32,
        );
    }

    let mut result = 0u32;
    if call_2f3_E(FN_8006D8A0_E, px, py, this as u32, flags, 3) != 0 {
        result = 0x0080_0000;
    }
    result |= call_2f3_E(FN_8006D9B0_E, px, py, this as u32, flags, 3);
    result
}

// ---------------------------------------------------------------------------
// 0x8006E620 - classify one grid point
// ---------------------------------------------------------------------------

/// Classifies the tile holding `(x, y)`: queries the whole-tile grid at the
/// 16-unit truncation of both coordinates and returns one of four modes.
///
/// * `0` - no slope bit and no solid bit in `*out_a`;
/// * `1` - solid but flat (`0x8899` present, `0x100000` clear);
/// * `2` - slope bit `0x20` with a surface class other than `10`;
/// * `3` - slope bit `0x20` with class `10`, or solid with `0x100000`.
///
/// # Original
/// - Ghidra: `FUN_8006E620` at `0x8006E620` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006e620_FUN_8006e620.c`
/// - Extent: prologue `stwu r1,-0x40` at `0x8006E620`, epilogue
///   `addi r1,r1,0x40` / `bclr` at `0x8006E710`, so the real extent is
///   `0x8006E620..0x8006E714` = 244 bytes, exactly `functions.tsv` (the four
///   pad words `0x8006E714..0x8006E720` belong to no function).
/// - The export's `fctiwz`-to-int path is the two `fctiwz`/`stfd` pairs; the
///   `& 0xfff0` truncation is `rlwinm ..,0,16,27`.
///
/// # Arguments
/// - `x`, `y`: world point (`f1`, `f2`).
/// - `this`: gameplay actor (`r3`), only `+0xEC` (the terrain layer) is read.
/// - `out_a`: guest address (`r4`) receiving the `0x80070C40` mask word.
/// - `out_b`: guest address (`r5`) receiving the `0x80070C60` class word.
///
/// # Returns
/// The mode `0..=3` described above.
///
/// # Side effects
/// Two stores through the guest output pointers only.
///
/// # Safety
/// `this` must be live and both guest output addresses writable.
///
/// # Confidence
/// high - the export and the disassembly agree on every comparison.
pub unsafe fn d_bc_check_foot_saka_type(x: f32, y: f32, this: usize, out_a: usize, out_b: usize) -> u32 {
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let tile_x = ((x as i32) & 0xFFF0) as u32;
    let tile_y = ((y as i32) & 0xFFF0) as u32;

    let solid = platform::call3(FN_80070C40_E, tile_x, tile_y, layer);
    platform::write_u32(out_a, solid);
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let class = platform::call3(FN_80070C60_E, tile_x, tile_y, layer);
    platform::write_u32(out_b, class);

    let solid = platform::read_u32(out_a);
    if (solid & 0x20) == 0 {
        if (solid & 0x8899) != 0 {
            return if (solid & 0x0010_0000) != 0 { 3 } else { 1 };
        }
        0
    } else if (class & 0xFF) == 10 {
        if (solid & 0x8000) != 0 {
            3
        } else {
            1
        }
    } else {
        2
    }
}

// ---------------------------------------------------------------------------
// 0x8006E720 - the large landing/step driver
// ---------------------------------------------------------------------------

/// Resolves one step of the actor on the tile grid, including the multi-tile
/// scan, the slope push-out and the landing commit.
///
/// The body first derives a vertical offset from the grid record at `+0x08`
/// (word 0 bit 0 selects record word 2 or word 3, divided by `4096.0`), probes
/// `(pos.x, -(pos.y + offset))` with [`d_bc_check_foot_saka_type`], and - depending on the
/// returned mode - re-probes one tile further down (`floor(-y, 16) + 16`) or
/// `floor(-y, 16) - 0.1` (just above the tile), with the `fmod(offset, 2.75)` correction when the probe
/// reports a solid tile, `+0x88` has `0x4000`, `flags` lacks `0x10000` and
/// `+0xE2 == 1`.
///
/// A slope probe (`0x20`) promotes the mode to `2`, carries the probe point and
/// class word forward, and the body aborts unless the mode is `2` or `3`.
///
/// The surface plane is then `floor(-y, 16) + table[class & 0xFF].0 +
/// fmod(x, 2.75) * table[class & 0xFF].1`; the target `-(pos.y + offset)` is
/// compared against it with a `4.0`/`0.6` margin or, for a `0x8000` tile, the
/// `0.5 + |normal.x|` / `1.0` / `-4.0`..`0.5` reach window.
///
/// When `+0x88 & 0x6000` is clear and no wall was seen, the secondary vector's
/// point is ground-probed (`0x800757B0`), re-classified (`0x80070BA0`,
/// `0x8021`), and its `y` must sit within one tile of `floor(-y)` before the
/// state is committed.
///
/// # Original
/// - Ghidra: `FUN_8006E720` at `0x8006E720` (1668 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006e720_FUN_8006e720.c`
/// - Extent: prologue `stwu r1,-0xA0` at `0x8006E720`, epilogue
///   `addi r1,r1,0xA0` / `bclr` at `0x8006EDA0`, so the real extent is
///   `0x8006E720..0x8006EDA4` = 1668 bytes, exactly `functions.tsv` (the three
///   pad words before `0x8006EDB0` belong to no function).
/// - The export prints `FUN_8006e720(void)` and reads `r3`/`r4` back out of an
///   `undefined8` return of `FUN_802dcd70`; `0x802DCD70` is the outlined
///   `savegpr26_31` stub (`stw r26..r31, -0x18..-0x4(r11)` + `bclr`), so the
///   real arguments are the incoming `r3` (`this`) and `r4` (`flags`).
/// - Its `ldexpf`/`GQR0` blocks are the four `psq_st` saves of `f28..f31`.
///
/// # Arguments
/// - `this`: gameplay actor.
/// - `flags`: caller flag word (`r4`), tested for `0x10000` and `0x80000000`.
///
/// # Returns
/// The movement bits described in the section header, or `0`.
///
/// # Side effects
/// Writes `+0xE4`, `+0xBD`, `+0xBE`, `+0xE2`, `+0xBC`, `+0x9A`, `+0x9C`,
/// `+0x90`, the position's `y`, the secondary vector's `y`, and both `0xFFFF`
/// resets at `0x80429DA8`/`0x80429DAA`.
///
/// # Safety
/// `this` must be a live actor; `+0x08`, `+0x14`, `+0x18`, `+0x1C` must be
/// readable pointers and the tile/class tables initialised.
///
/// # Confidence
/// high - the flow, every mask and every constant come from the disassembly;
/// the callee *names* (`0x80070630`, `0x80070650`, `0x800706A0`, `0x800707E0`,
/// `0x80070820`, `0x8006EDB0`) are inferred from their arguments and use here.
pub unsafe fn d_bc_check_foot_saka(this: usize, flags: u32) -> u32 {
    crate::game::layouts::DBc::at(this as usize).set_unk_e4(0);

    // `fctiwz` gives the integer minimum for NaN; Rust casts NaN to zero.
    let truncate = |v: f32| if v.is_nan() { i32::MIN } else { v as i32 };
    let record = crate::game::layouts::DBc::at(this as usize).unk_8() as usize;
    let saved_state_bits = crate::game::layouts::DBc::at(this as usize).unk_88() & 0x6000;
    let scale = platform::read_f32(F32_SCALE_4096_8042BC74_E);
    let word = SBcSensorS::at(record).unk_0();
    let offset = if (word & 1) == 0 {
        crate::game::layouts::RecDBcCheckFootSakaRecord::at(record as usize).unk_8() as i32 as f32 / scale
    } else if (word & 1) == 1 {
        crate::game::layouts::RecDBcCheckFootSakaRecord::at(record as usize).unk_c() as i32 as f32 / scale
    } else {
        // observed: the second test is redundant (the low bit is 0 or 1), but
        // the original keeps a third path that leaves the offset unset.
        0.0
    };

    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let px = MVec2::at(pos).x();
    let mut py = -(MVec2::at(pos).y() + offset);
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;

    let a1_local = crate::platform::GuestLocal::new(0u32);
    let b1_local = crate::platform::GuestLocal::new(0u32);
    let a2_local = crate::platform::GuestLocal::new(0u32);
    let b2_local = crate::platform::GuestLocal::new(0u32);
    let (a1_addr, b1_addr, a2_addr, b2_addr) = (
        a1_local.as_mut_ptr() as usize,
        b1_local.as_mut_ptr() as usize,
        a2_local.as_mut_ptr() as usize,
        b2_local.as_mut_ptr() as usize,
    );

    let mut mode = crate::platform::in_frame(0x8006_E620, || d_bc_check_foot_saka_type(px, py, this, a1_addr, b1_addr));
    let mut a1 = platform::read_u32(a1_addr);
    let mut b1 = platform::read_u32(b1_addr);
    let mut a2 = 0u32;
    let mut b2 = 0u32;
    let mut candidate = py;
    let mut wall = false;

    if mode == 0 {
        // observed: `rlwinm r6,r0,0,0,27` / `addi r0,r6,16`, then an unsigned
        // conversion (`0x4330000000000000` at `0x8042BC80`, no `xoris`).
        candidate = ((truncate(py) & !0x0F).wrapping_add(16) as u32) as f32;
        crate::platform::in_frame(0x8006_E620, || d_bc_check_foot_saka_type(px, candidate, this, a2_addr, b2_addr));
        a2 = platform::read_u32(a2_addr);
        b2 = platform::read_u32(b2_addr);
        if (a2 & 0x8899) != 0
            && (crate::game::layouts::DBc::at(this as usize).unk_88() & 0x4000) != 0
            && (flags & 0x0001_0000) == 0
            && crate::game::layouts::DBc::at(this as usize).unk_e2() == 1
        {
            let correction = platform::fsubs(
                fmod_period_E(py) as f64,
                read_f32(F32_SIXTEEN_8042BC58_E) as f64,
            );
            if correction > read_f32(F32_NEG_TWO_8042BC88_E) {
                MVec2::at(pos).set_y(platform::fadds(MVec2::at(pos).y() as f64, correction as f64));
            }
        }
    } else if mode == 1 || mode == 3 {
        // observed: the tile's top (unsigned conversion) minus `0.1`
        // (`lfs f0,-0x7408(r2)` = `0x8042BC78`, `fsubs f28,f2,f0`): the
        // probe is just above the tile, not inside it.
        candidate = platform::fsubs(
            ((truncate(py) & !0x0F) as u32) as f32 as f64,
            read_f32(F32_TENTH_8042BC78_E) as f64,
        );
        crate::platform::in_frame(0x8006_E620, || d_bc_check_foot_saka_type(px, candidate, this, a2_addr, b2_addr));
        a2 = platform::read_u32(a2_addr);
        b2 = platform::read_u32(b2_addr);
        if (a2 & 0x20) != 0 && (a2 & 0x8000) != 0 && mode != 3 {
            a2 &= !0x20;
        }
        if (a2 & 0x20) != 0 && (a1 & 0x0200_0000) != 0 {
            wall = true;
        }
    }

    if (a2 & 0x20) != 0 {
        a1 = a2;
        mode = 2;
        b1 = b2;
        py = candidate;
    }
    if mode != 2 && mode != 3 {
        return 0;
    }

    let class_index = (b1 & 0xFF) as usize;
    let pair = TABLE_802EF3F0_E + class_index * 8;
    // observed: `fmuls f2,f2,f1` / `fadds f1,f1,f2` / `fadds f28,f2,f1`: the
    // tile's top (unsigned conversion) plus (`table.0` + fmod * `table.1`).
    let plane = platform::fadds(
        ((truncate(py) & !0x0F) as u32) as f32 as f64,
        platform::fadds(
            platform::read_f32(pair) as f64,
            platform::fmuls(fmod_period_E(px) as f64, crate::game::layouts::RecDBcCheckFootSakaPair::at(pair as usize).unk_4() as f64) as f64,
        ) as f64,
    );
    let mut target = -(MVec2::at(pos).y() + offset);
    let side = crate::game::layouts::DBc::at(this as usize).unk_1c() as usize;

    if (a1 & 0x8000) == 0 {
        if crate::game::layouts::RecDBcCheckFootSakaSide::at(side as usize).unk_4() <= read_f32(F32_ZERO_8042BC40_E)
            && saved_state_bits != 0
        {
            target += read_f32(F32_FOUR_8042BC90_E);
        }
        if target < plane - read_f32(F32_SIX_TENTHS_8042BC98_E) {
            return 0;
        }
    } else {
        let half = crate::game::layouts::RecDBcCheckFootSakaSide::at(side as usize).unk_0().abs();
        let mut reach = read_f32(F32_HALF_8042BC8C_E) + half;
        if reach < read_f32(F32_ONE_8042BC68_E) {
            reach = read_f32(F32_ONE_8042BC68_E);
        }
        let mut vertical = crate::game::layouts::RecDBcCheckFootSakaSide::at(side as usize).unk_4();
        if vertical > reach {
            return 0;
        }
        if saved_state_bits == 0 {
            if target < plane - read_f32(F32_ONE_8042BC68_E) {
                return 0;
            }
            if vertical < read_f32(F32_NEG_FOUR_8042BC94_E) {
                vertical = read_f32(F32_NEG_FOUR_8042BC94_E);
            }
            if read_f32(F32_HALF_8042BC8C_E) < vertical {
                vertical = read_f32(F32_HALF_8042BC8C_E);
            }
            // observed: `fadds f1,f1,f3` (1.0 + |x|), `fadds f1,f2,f1` (-v + that),
            // `fadds f1,f28,f1` (plane + that).
            let ceiling = plane + (-vertical + (read_f32(F32_ONE_8042BC68_E) + half));
            if target > ceiling {
                return 0;
            }
        } else {
            if vertical <= read_f32(F32_ZERO_8042BC40_E) {
                target += read_f32(F32_FOUR_8042BC90_E);
            }
            if target < plane - read_f32(F32_ONE_8042BC68_E) {
                return 0;
            }
        }
    }

    if saved_state_bits == 0 && !wall {
        if mode == 3 && plane + read_f32(F32_EIGHT_8042BC44_E) < target {
            return 0;
        }
        let probe_origin = crate::game::layouts::DBc::at(this as usize).unk_18() as usize;
        let mut point = crate::platform::GuestLocal::new( [
            crate::game::layouts::RecDBcCheckFootSakaProbeOrigin::at(probe_origin as usize).unk_0(),
            crate::game::layouts::RecDBcCheckFootSakaProbeOrigin::at(probe_origin as usize).unk_4() + offset,
            0.0f32,
        ]);
        if w18_ground_probe(
            point.as_ptr(),
            point.as_mut_ptr().add(1),
            layer,
            1,
            0xFFFF_FFFF,
        ) == 0
        {
            return 0;
        }
        let ground = call_2f1_E(FN_80070BA0_E, point[0], point[1], layer);
        if (ground & 0x8021) == 0 {
            return 0;
        }
        if point[1] < -(read_f32(F32_SIXTEEN_8042BC58_E) + plane) {
            return 0;
        }
        let here = truncate(crate::game::layouts::RecDBcCheckFootSakaProbeOrigin::at(probe_origin as usize).unk_4() + offset);
        let floor_here = truncate(point[1]);
        if here < floor_here {
            return 0;
        }
        if here > truncate(point[1] + read_f32(F32_SIXTEEN_8042BC58_E)) {
            return 0;
        }
    }

    let previous_state = platform::call1(FN_800707E0_E, this as u32);
    let previous_id = crate::game::layouts::DBc::at(this as usize).unk_be() as i16;
    if crate::platform::in_frame(0x8006_EDB0, || d_bc_check_saka_fly(this, class_index as u32, flags)) != 0 {
        return 0;
    }

    let mut result = if class_index == 10 { 0x2000u32 } else { 0x4000u32 };
    if (a1 & 0x8000) != 0 {
        result |= 0x0020_0000;
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_bd(10);
    crate::game::layouts::DBc::at(this as usize).set_unk_be(platform::read_u16(TABLE_802EF55C_E));
    crate::game::layouts::DBc::at(this as usize).set_unk_e2(2);
    if (flags & 0x8000_0000) == 0 {
        let state_id = crate::game::layouts::GlbTable802ef548EAt802ef548::at(TABLE_802EF548_E as usize).unk_0(class_index);
        MVec2::at(pos).set_y(-plane - offset);
        crate::game::layouts::DBc::at(this as usize).set_unk_bd(b1 as u8);
        crate::game::layouts::DBc::at(this as usize).set_unk_be(state_id);
        if class_index != 10 {
            let next = platform::call2(
                FN_80070820_E,
                this as u32,
                (crate::game::layouts::RecDBcCheckFootSakaSide::at(side as usize).unk_0() < read_f32(F32_ZERO_8042BC40_E)) as u32,
            );
            crate::game::layouts::DBc::at(this as usize).set_unk_e2(next as u8);
        }
    }
    platform::call2(FN_80070650_E, this as u32, b1);
    if previous_id != 0 {
        if platform::call1(FN_800707E0_E, this as u32) != previous_state {
            crate::game::layouts::DBc::at(this as usize).set_unk_bc(crate::game::layouts::DBc::at(this as usize).unk_bc() | 4);
        }
    }
    if crate::game::layouts::DBc::at(this as usize).unk_a4() == 7 {
        crate::game::layouts::RecDBcCheckFootSakaSide::at(side as usize).set_unk_4( read_f32(F32_ZERO_8042BC40_E));
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_e4(1);
    crate::game::layouts::DBc::at(this as usize).set_unk_9a(px as i32 as u16);
    DBcStageFieldsS::at(this).set_unk_9c(py as i32 as u16);
    if crate::game::layouts::DBc::at(this as usize).unk_90() == 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_90(a1);
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8006EDB0 - the landing predicate
// ---------------------------------------------------------------------------

/// Tests whether the contact at grid index `index` should produce the `0x2000`
/// landing bit.
///
/// With `+0x88 & 0x4000` set, the test needs `flags` bit `0x10000`, `+0xE2 ==
/// 1`, `+0xE3` equal to the "normal points down" flag and
/// `0x80070870(this, down, index)` unequal to `1`.
///
/// With that bit clear, the test needs the table byte at `0x802EF520 + index`
/// to be `4`, `|normal.x| > 1.5`, and the direction table byte at
/// `0x802EF534 + index` to equal the same "points down" flag.
///
/// # Original
/// - Ghidra: `FUN_8006EDB0` at `0x8006EDB0` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006edb0_FUN_8006edb0.c`
/// - Extent: prologue `stwu r1,-0x10` at `0x8006EDB0`, epilogue
///   `addi r1,r1,0x10` / `bclr` at `0x8006EE80`, so the real extent is
///   `0x8006EDB0..0x8006EE84` = 212 bytes, exactly `functions.tsv`.
///
/// # Arguments
/// - `this`: gameplay actor.
/// - `index`: tile class byte taken from the contact word (`b1 & 0xFF`).
/// - `flags`: caller flag word (`r5`), tested for `0x10000`.
///
/// # Returns
/// `0x2000` when the landing is accepted, otherwise `0`.
///
/// # Safety
/// `this` must be live; both class tables must be readable at `index < 16`.
///
/// # Confidence
/// high - the export and the disassembly agree on all three conditions.
pub unsafe fn d_bc_check_saka_fly(this: usize, index: u32, flags: u32) -> u32 {
    let normal = crate::game::layouts::DBc::at(this as usize).unk_1c() as usize;
    let normal_x = platform::read_f32(normal);
    let down = normal_x < read_f32(F32_ZERO_8042BC40_E);
    let down_flag = down as u32;

    if (crate::game::layouts::DBc::at(this as usize).unk_88() & 0x4000) == 0 {
        if crate::game::layouts::GlbTable802ef520EAt802ef520::at(TABLE_802EF520_E as usize).unk_0(index as usize) == 4
            && normal_x.abs() > read_f32(F32_ONE_AND_HALF_8042BC9C_E)
            && crate::game::layouts::GlbTable802ef534EAt802ef534::at(TABLE_802EF534_E as usize).unk_0(index as usize) as u32 == down_flag
        {
            return 0x2000;
        }
        return 0;
    }

    if (flags & 0x0001_0000) == 0 || crate::game::layouts::DBc::at(this as usize).unk_e2() != 1 {
        return 0;
    }
    if down_flag != crate::game::layouts::DBc::at(this as usize).unk_e3() as u32 {
        return 0;
    }
    if platform::call3(FN_80070870_E, this as u32, down_flag, index) == 1 {
        return 0;
    }
    0x2000
}

// ---------------------------------------------------------------------------
// 0x8006EF40 - the sloped-ground entry
// ---------------------------------------------------------------------------

/// Head test of an actor against tiles and solid objects, using the sensor record
/// at `+0x0C`; returns flags.
///
/// Clears `+0xA8`, bumps the animation id `+0xAC` to `0x10` (keeping the old
/// value in `+0xAD`), clears `0x08` in `+0xE0` and resets both `0xFFFF`
/// counters. The record's first word is or-ed with a bit selected from `flags`
/// (`0x20000` -> `0x80000000`, `0x10000` -> `0x20000000`, otherwise
/// `0x80000000` or `0x40000000` when `0x8000` is set) and resolved through
/// `0x8006F7E0`.
///
/// A non-zero resolution returns that word. Otherwise the body writes
/// `+0xC0 = 10` and `+0xC2 = 0xF605`, dispatches to [`d_bc_check_head_one`]
/// (selector bit 0 clear) or [`d_bc_check_head_many`] (bit 0 set), and - when bit 2 is
/// clear - merges the hidden-`r12` virtual call result into bits 2..5. Finally
/// `0x80` of `+0xE0` is cleared, and the top six result bits are merged into
/// `+0x88` (whose low 26 bits are preserved).
///
/// # Original
/// - Ghidra: `FUN_8006EF40` at `0x8006EF40` (404 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006ef40_FUN_8006ef40.c`
/// - Extent: prologue `stwu r1,-0x20` at `0x8006EF40`, epilogue
///   `addi r1,r1,0x20` / `bclr` at `0x8006F0D0`, so the real extent is
///   `0x8006EF40..0x8006F0D4` = 404 bytes, exactly `functions.tsv`.
///
/// # Arguments
/// - `this`: gameplay actor.
/// - `flags`: caller flag word (`r4`), tested for `0x1FE000`, `0x20000`,
///   `0x10000`, `0x8000` and `0x4`.
///
/// # Returns
/// The top six bits of the movement result (`result & 0xFC000000`).
///
/// # Side effects
/// Writes `+0xAD`, `+0xAC`, `+0xA8`, `+0xE0`, `+0xC0`, `+0xC2`, `+0x88`, both
/// `0xFFFF` counters, and whatever [`d_bc_check_head_one`]/[`d_bc_check_head_many`] write.
///
/// # Safety
/// `this` must be live and `+0x0C` must point at a grid record.
///
/// # Confidence
/// high - every branch and mask is literal; the dispatch now resolves the
/// `0x80355F14` descriptor and forwards `0.0f` in `f1` plus `selector` in `r4`,
/// which is the shipped register assignment at `0x8006F060..0x8006F074`.
pub unsafe fn d_bc_check_head(this: usize, flags: u32) -> u32 {
    let record = crate::game::layouts::DBc::at(this as usize).unk_c() as usize;
    if record == 0 {
        return 0;
    }

    crate::game::layouts::GlbDat80429da8EAt80429da8::at(DAT_80429DA8_E as usize).set_unk_2( 0xFFFF);
    platform::write_u16(DAT_80429DA8_E, 0xFFFF);
    crate::game::layouts::DBc::at(this as usize).set_unk_ad(crate::game::layouts::DBc::at(this as usize).unk_ac());
    crate::game::layouts::DBc::at(this as usize).set_unk_ac(0x10);
    crate::game::layouts::DBc::at(this as usize).set_unk_a8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_e0(crate::game::layouts::DBc::at(this as usize).unk_e0() & !0x08);

    let base = SBcSensorS::at(record).unk_0();
    let mut selector = base;
    if (flags & 0x001F_E000) != 0 {
        if (flags & 0x0002_0000) != 0 {
            selector = base | 0x8000_0000;
        } else if (flags & 0x0001_0000) != 0 {
            selector = base | 0x2000_0000;
        } else {
            selector = base | 0x8000_0000;
            if (flags & 0x8000) != 0 {
                selector = base | 0x4000_0000;
            }
        }
    }

    let mut result = platform::call2(FN_8006F7E0_E, this as u32, selector);
    if result == 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_c0(10);
        crate::game::layouts::DBc::at(this as usize).set_unk_c2(platform::read_u16(TABLE_802EF584_E));
        if (selector & 1) == 0 {
            result = crate::platform::in_frame(0x8006_F0E0, || d_bc_check_head_one(this, crate::game::layouts::DBc::at(this as usize).unk_c() as usize, selector));
        } else if (selector & 1) == 1 {
            result = crate::platform::in_frame(0x8006_F1D0, || d_bc_check_head_many(this, crate::game::layouts::DBc::at(this as usize).unk_c() as usize, selector));
        }
        if (selector & 4) == 0 {
            let extra = interface_call_f32_1::<u32>(
                0x8035_5F14,
                this as u32,
                0,
                read_f32(F32_ZERO_8042BC40_E),
                selector,
            );
            if extra != 0 {
                result = (result & 0xC3FF_FFFF) | extra;
            }
        }
    }

    if (crate::game::layouts::DBc::at(this as usize).unk_e0() & 0x80) != 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_e0(crate::game::layouts::DBc::at(this as usize).unk_e0() & 0x77);
    }
    let top = result & 0xFC00_0000;
    crate::game::layouts::DBc::at(this as usize).set_unk_88((crate::game::layouts::DBc::at(this as usize).unk_88() & 0x03FF_FFFF) | top);
    top
}

// ---------------------------------------------------------------------------
// 0x8006F0E0 - one grid-record move at the record's own offset
// ---------------------------------------------------------------------------

/// Moves the actor by the record's own fixed-point offset and resolves the
/// contact at that point.
///
/// The record words at `+4`/`+8` are signed offsets scaled by `4096.0`; the
/// probe point is `pos + (a/4096, b/4096)`. Then:
/// * `0x8006F3E0` at that point, top bit cleared;
/// * the two `0xFFFF` counters are reset;
/// * `0x8006F600` at the same point is or-ed in;
/// * `0x8006F750(y, this, bits, mode)` commits the result.
///
/// # Original
/// - Ghidra: `FUN_8006F0E0` at `0x8006F0E0` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f0e0_FUN_8006f0e0.c`
/// - Extent: prologue `stwu r1,-0x30` at `0x8006F0E0`, epilogue
///   `addi r1,r1,0x30` / `bclr` at `0x8006F1C4`, so the real extent is
///   `0x8006F0E0..0x8006F1C8` = 232 bytes, exactly `functions.tsv`.
///
/// # Arguments
/// - `this`: gameplay actor.
/// - `record`: grid record pointer (`*(this + 0x0C)`), words `+4`/`+8` read.
/// - `mode`: `r5`, forwarded to all three helpers.
///
/// # Returns
/// The accumulated movement bits with bit 31 cleared (that bit becomes the
/// `0x8006F750` "pushed left/right" decision and is dropped here).
///
/// # Safety
/// `record` must be readable for twelve bytes and `this` live.
///
/// # Confidence
/// high - both offsets, the two helper calls and the bit mask are literal.
pub unsafe fn d_bc_check_head_one(this: usize, record: usize, mode: u32) -> u32 {
    let scale = platform::read_f32(F32_SCALE_4096_8042BC74_E);
    let offset_x = crate::game::layouts::RecDBcCheckHeadOneRecord::at(record as usize).unk_4() as i32 as f32 / scale;
    let offset_y = crate::game::layouts::RecDBcCheckHeadOneRecord::at(record as usize).unk_8() as i32 as f32 / scale;

    let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let px = MVec2::at(pos).x();
    let py = MVec2::at(pos).y();
    let x = px + offset_x;
    let y = py + offset_y;

    let mut result = crate::platform::in_frame(0x8006_F3E0, || d_bc_check_head_f3e0(x, y, this, mode)) & 0x7FFF_FFFF;

    crate::game::layouts::GlbDat80429da8EAt80429da8::at(DAT_80429DA8_E as usize).set_unk_2( 0xFFFF);
    platform::write_u16(DAT_80429DA8_E, 0xFFFF);

    result |= call_2f2_E(FN_8006F600_E, px + offset_x, py + offset_y, this as u32, mode);
    call_1f3_E(FN_8006F750_E, y, this as u32, result, mode);
    result
}

// ---------------------------------------------------------------------------
// 0x8006F1D0 - the scanned column
// ---------------------------------------------------------------------------

/// Scans the whole tile column of a grid record and resolves the contact at
/// every step.
///
/// The record's words at `+4`, `+8` are the signed `x` limits and `+0xC` the
/// `y` offset (all `/4096.0`, with the smaller limit used first). The first
/// loop probes at `(pos.x + cursor, pos.y + offset)`, stepping the cursor by
/// `8.0` (`0x8006D120`) until it reaches the limit; the second loop repeats
/// with `0x8006F600`. Bit `0x40000000` is counted in both loops, bits
/// `0x3C000000` in the first only; a set bit 31 widens the window by `1.0` on
/// each side before the second loop and is then dropped. When the two counts
/// differ, `0x40000000` is dropped from the result.
///
/// # Original
/// - Ghidra: `FUN_8006F1D0` at `0x8006F1D0` (520 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f1d0_FUN_8006f1d0.c`
/// - Extent: prologue `stwu r1,-0x70` at `0x8006F1D0`, epilogue
///   `addi r1,r1,0x70` / `bclr` at `0x8006F3D4`, so the real extent is
///   `0x8006F1D0..0x8006F3D8` = 520 bytes, exactly `functions.tsv`.
/// - The export prints `FUN_8006f1d0(undefined4, undefined4, undefined4)` and
///   recovers the arguments from `FUN_802dcd74`; that address is the outlined
///   `savegpr27_31` stub, so the real arguments are `r3` (`this`), `r4` (the
///   record) and `r5` (`mode`). Its `GQR0`/`ldexpf` blocks are the three
///   `psq_st` saves.
///
/// # Arguments
/// - `this`: gameplay actor.
/// - `record`: grid record pointer; words `+4`, `+8`, `+0xC`.
/// - `mode`: `r5`, forwarded to every contact call.
///
/// # Returns
/// The or-ed movement bits of both scans.
///
/// # Safety
/// `record` must be readable for sixteen bytes and `this` live.
///
/// # Confidence
/// high - the two loops, the `8.0` step, the two counters and the bit
/// corrections are all literal.
pub unsafe fn d_bc_check_head_many(this: usize, record: usize, mode: u32) -> u32 {
    let scale = platform::read_f32(F32_SCALE_4096_8042BC74_E);
    let first = crate::game::layouts::RecDBcCheckHeadManyRecord::at(record as usize).unk_4() as i32;
    let second = crate::game::layouts::RecDBcCheckHeadManyRecord::at(record as usize).unk_8() as i32;
    let offset_y = crate::game::layouts::RecDBcCheckHeadManyRecord::at(record as usize).unk_c() as i32 as f32 / scale;

    let (low, high) = if first < second {
        (first, second)
    } else {
        (second, first)
    };
    // f30 / f29 of the original: the column's start and end.
    let mut start = low as f32 / scale;
    let mut limit = high as f32 / scale;
    let mut cursor = crate::platform::GuestLocal::new(start);

    let mut result = 0u32;
    let mut wall_count = 0u32;
    let mut slope_count = 0u32;
    let mut point = [0.0f32; 2];

    loop {
        // 0x8006F2A4: +0x14 is read again for every sample.
        let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
        point[0] = MVec2::at(pos).x() + *cursor;
        point[1] = MVec2::at(pos).y() + offset_y;
        result |= crate::platform::in_frame(0x8006_F3E0, || d_bc_check_head_f3e0(point[0], point[1], this, mode));
        if (result & 0x4000_0000) != 0 {
            wall_count += 1;
        }
        if (result & 0x3C00_0000) != 0 {
            slope_count += 1;
        }
        // `0x8006D120` steps the cursor in place by `8.0` and reports the end
        // of the column.
        if call_1f1_E(FN_8006D120_E, limit, (cursor.as_mut_ptr() as *mut f32) as u32) != 0 {
            break;
        }
    }

    crate::game::layouts::GlbDat80429da8EAt80429da8::at(DAT_80429DA8_E as usize).set_unk_2( 0xFFFF);
    platform::write_u16(DAT_80429DA8_E, 0xFFFF);
    if (result & 0x8000_0000) != 0 {
        result &= 0x7FFF_FFFF;
        start -= read_f32(F32_ONE_8042BC68_E);
        limit += read_f32(F32_ONE_8042BC68_E);
    }
    // 0x8006F328: the second sweep starts again from the column's start (f30),
    // not from where the first one stopped.
    *cursor = start;

    loop {
        let pos = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
        point[0] = MVec2::at(pos).x() + *cursor;
        point[1] = MVec2::at(pos).y() + offset_y;
        result |= call_2f2_E(FN_8006F600_E, point[0], point[1], this as u32, mode);
        if (result & 0x4000_0000) != 0 {
            wall_count += 1;
        }
        if call_1f1_E(FN_8006D120_E, limit, (cursor.as_mut_ptr() as *mut f32) as u32) != 0 {
            break;
        }
    }

    call_1f3_E(
        FN_8006F750_E,
        MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_14() as usize).y() + offset_y,
        this as u32,
        result,
        mode,
    );
    if slope_count != wall_count {
        result &= 0xBFFF_FFFF;
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8006F3E0 - the single-point contact test
// ---------------------------------------------------------------------------

/// The leaf contact test the two sweeps call for every sample: probe the tile,
/// run the three contact handlers and return the contact bits.
///
/// The export's guard chain is literal: `0x800704D0` must accept the point,
/// `0x80070BA0`/`0x80070BF0` must not both be zero, `0x8006D160` routes to
/// `0x8006D170(.., 1)` and aborts, `0x8006D3B0` aborting returns `0`, and a
/// positive normal `y` asks `0x8006D6D0(.., 2)`, whose success returns
/// `0x40000000` immediately. Then `0x8006D460(.., 3)` and:
/// * no `0x4899` bits - return `0`;
/// * `0x14` - set bit 31;
/// * `0x10` with `flags & 0x800000` and `flags & 0x10000000` - return `0`;
/// * unless `0x2000` is set with a non-positive normal `y`, the climb
///   classifier `0x80070A40` returning `0` sets `0x10000000` and `2` sets
///   `0x04000000`, both followed by `0x800706A0(this, class)`.
///
/// # Original
/// - Ghidra: `FUN_8006F3E0` at `0x8006F3E0` (544 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f3e0_FUN_8006f3e0.c`
/// - Extent: prologue `stwu r1,-0x50` at `0x8006F3E0`, epilogue
///   `addi r1,r1,0x50` / `bclr` at `0x8006F5FC`, so the real extent is
///   `0x8006F3E0..0x8006F600` = 544 bytes, exactly `functions.tsv`.
/// - The export prints `FUN_8006f3e0(undefined8, double)` and pulls the
///   arguments out of `FUN_802dcd74` (the outlined `savegpr27_31` stub), so the
///   real arguments are `f1`/`f2` (`x`/`y`) and `r3`/`r4` (`this`/`flags`).
///   Its two `GQR0` blocks are the two `psq_st` saves.
///
/// # Arguments
/// - `x`, `y`: the sample point (`f1`, `f2`).
/// - `this`: gameplay actor.
/// - `flags`: caller flag word (`r4`), tested for `0x800000` and `0x10000000`.
///
/// # Returns
/// The contact bits, `0x40000000` for the step-over case, or `0`.
///
/// # Safety
/// `this` must be live and the tile tables readable.
///
/// # Confidence
/// high - the guard chain, all six masks and both climb results are literal.
pub unsafe fn d_bc_check_head_f3e0(x: f32, y: f32, this: usize, flags: u32) -> u32 {
    if call_2f0_E(FN_800704D0_E, x, y) == 0 {
        return 0;
    }
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let solid = call_2f1_E(FN_80070BA0_E, x, y, layer);
    let class = call_2f1_E(FN_80070BF0_E, x, y, layer);
    if solid == 0 && class == 0 {
        return 0;
    }

    let mut point = crate::platform::GuestLocal::new( [x, y, 0.0f32]);
    if platform::call1(FN_8006D160_E, solid) != 0 {
        platform::call6(
            FN_8006D170_E,
            this as u32,
            solid,
            class,
            flags,
            point.as_mut_ptr() as u32,
            1,
        );
        return 0;
    }
    // 0x8006F4C8: a non-zero answer ends the test.
    if platform::call5(
        FN_8006D3B0_E,
        this as u32,
        solid,
        class,
        flags,
        point.as_mut_ptr() as u32,
    ) != 0
    {
        return 0;
    }

    let side = crate::game::layouts::DBc::at(this as usize).unk_1c() as usize;
    if crate::game::layouts::RecDBcCheckHeadF3e0Side::at(side as usize).unk_4() > read_f32(F32_ZERO_8042BC40_E)
        && call_2f3_E(FN_8006D6D0_E, x, y, this as u32, flags, 2) != 0
    {
        return 0x4000_0000;
    }

    call_2f2_E(FN_8006D460_E, x, y, this as u32, 3);

    let mut result = 0u32;
    if (solid & 0x4899) == 0 {
        return 0;
    }
    if (solid & 0x14) != 0 {
        result = 0x8000_0000;
    }
    if (solid & 0x10) != 0
        && (flags & 0x0080_0000) != 0
        && (flags & 0x1000_0000) != 0
    {
        return 0;
    }
    if (solid & 0x2000) == 0
        || crate::game::layouts::RecDBcCheckHeadF3e0Side::at(side as usize).unk_4() > read_f32(F32_ZERO_8042BC40_E)
    {
        let climb = call_2f1_E(FN_80070A40_E, x, y, layer);
        if climb == 0 {
            result |= 0x1000_0000;
            platform::call2(FN_800706A0_E, this as u32, class);
        } else if climb == 2 {
            result |= 0x0400_0000;
            platform::call2(FN_800706A0_E, this as u32, class);
        }
    }
    result
}

// ---------------------------------------------------------------------------
// 0x8006F600 - re-probe a moved point and run the two step tests
// ---------------------------------------------------------------------------

/// Re-probes a point after a movement step and returns the accumulated step
/// flags from `0x8006D8A0` (`0x8400_0000` on a hit) and `0x8006D9B0`.
///
/// Sequence (observed):
/// 1. `0x800704D0(x, y)`; when the `0x10`-unit cell is unchanged the body
///    returns `0` without probing anything;
/// 2. `0x80070BA0(x, y, layer)` gives the flag word; the companion
///    `0x80070BF0(x, y, layer)` is called and its result discarded;
/// 3. when `0x2000` is set, the height at `[+0x1C] + 4` must be strictly
///    positive *and* the low nibble of `-(int)y` must be `8..15`, otherwise the
///    body returns `0`;
/// 4. when that height is negative and the caller's `0x0400_0000` bit is clear,
///    the body returns `0` as well;
/// 5. otherwise the two step tests run with mode `2`.
///
/// # Original
/// - Ghidra: `FUN_8006f600` at `0x8006F600` (324 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f600_FUN_8006f600.c`
/// - observed: `blr` at `0x8006F740`, so the 324-byte size is the real extent.
/// - observed: `mr r29,r3` / `mr r30,r4` at `0x8006F634`/`0x8006F62C`, so the
///   arguments are `r3 = this`, `r4 = flags`; `f1`/`f2` are the point. The
///   export's `param_4` is really `r4`, which is why its `0x0400_0000` test
///   appears to read a fifth register: `rlwinm. r0,r30,0,5,5` at `0x8006F6C4`
///   reads `r4`.
/// - observed: the two compares at `0x8006F694`/`0x8006F6BC` are `fcmpo` of
///   `[ [+0x1C] + 4 ]` against `0.0f`, not against a value from `r2`.
///
/// # Arguments
/// - `x`, `y`: the probe point (`f1`, `f2`).
/// - `this`: actor; `+0xEC` is the layer byte and `+0x1C` a pointer whose `+4`
///   word is the height the gates test.
/// - `flags`: the caller's status word; only bit `0x0400_0000` is read.
///
/// # Returns
/// `0` on any gate, otherwise the two step tests' merged flags.
///
/// # Side effects
/// The cell-cache update inside `0x800704D0` and whatever the two step tests
/// and the probes do.
///
/// # Safety
/// `this` must be live and `[+0x1C]` must point at a readable word pair.
///
/// # Confidence
/// high - every gate, mask and call is literal; the bit values are the ones
/// `src/game/stage.rs` documents for the same two step tests.
pub unsafe fn d_bc_check_head_block(x: f32, y: f32, this: usize, flags: u32) -> u32 {
    if call_f32x2_0_F(FN_800704D0_F, x, y) == 0 {
        return 0;
    }

    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let code = call_f32x2_u32_F(FN_80070BA0_F, x, y, layer);
    // observed: `0x8006F668` calls the companion probe and drops `r3`.
    let _ = call_f32x2_u32_F(FN_80070BF0_F, x, y, layer);

    let height = MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_1c() as usize).y();
    if code & 0x2000 != 0 {
        // observed: `bc 4,1` at `0x8006F698` returns 0 unless `height > 0`.
        if !(height > 0.0) {
            return 0;
        }
        // observed: `fneg` + `fctiwz` + `rlwinm 0,28,31` at
        // `0x8006F670..0x8006F6A4`, so only the low nibble of `-(int)y`
        // matters and the value must be `8..15`.
        if ((-y) as i32 & 0xF) < 8 {
            return 0;
        }
    }

    // observed: `bc 4,0` at `0x8006F6C0` skips the flag test when the height is
    // not negative; `rlwinm. r0,r30,0,5,5` then tests `0x0400_0000`.
    if height < 0.0 && flags & 0x0400_0000 == 0 {
        return 0;
    }

    let mut result = 0u32;
    if call_f32x2_u32x3_F(FN_8006D8A0_F, x, y, this as u32, flags, 2) != 0 {
        // observed: `oris r31,r31,0x8400` at `0x8006F6F8`.
        result = 0x8400_0000;
    }
    result | call_f32x2_u32x3_F(FN_8006D9B0_F, x, y, this as u32, flags, 2)
}

// ---------------------------------------------------------------------------
// 0x8006F750 - snap the stored height down to a cell edge
// ---------------------------------------------------------------------------

/// Lowers the stored height at `[+0x14] + 4` by the distance that separates it
/// from the cell-aligned value above it.
///
/// `delta = (0.1 + (float)(aligned)) - value`, and the store only happens when
/// `delta < 0`. `aligned` is the signed 16-bit truncation of `value` with the
/// low `3` or `4` bits cleared: the original masks `0x7` when the caller's
/// `0x1000_0000` bit is set and `0xF` otherwise.
///
/// # Original
/// - Ghidra: `FUN_8006f750` at `0x8006F750` (132 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f750_FUN_8006f750.c`
/// - observed: `blr` at `0x8006F7D0`, so the 132-byte size is the real extent.
/// - observed: the entry word `0x54A00001` (`rlwinm. r0,r5,0,0,0`) is the
///   compiler's test of `r5` bit `0`, not an instruction of the body: it sits
///   before the `stwu` at `0x8006F754`.
/// - observed: `andis. r0,r4,0x1400` at `0x8006F75C`, then
///   `rlwinm. r0,r4,0,3,3` at `0x8006F764` choosing `15` / `7`, then
///   `extsh` + `andc` + `xoris` + `fsubs` + `fadds` + `fsubs` + `fcmpo` and
///   the single `stfs` at `0x8006F7C8`.
///
/// # Arguments
/// - `this`: actor; `+0x14` is the pointer to the position pair whose `+4`
///   word is adjusted.
/// - `value`: the height to compare against (`f1`).
/// - `flags_a`: direction/limit word (`r4`); `0x1400_0000` gates the body and
///   `0x1000_0000` selects the `1/8` grid instead of the `1/16` grid.
/// - `flags_b`: status word (`r5`); bit `0` suppresses the whole body.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// At most one `stfs` into the actor's position pair.
///
/// # Safety
/// `this + 0x14` must hold a writable pointer.
///
/// # Confidence
/// medium - the mask, the sign handling and the store are literal; the role of
/// the two flag bits and of the `0.1f` tolerance is `// inferred:` from
/// [`d_bc_check_head_saka`], which uses the same constant for the same snap test.
pub unsafe fn d_bc_check_head_rev(this: usize, value: f32, flags_a: u32, flags_b: u32) {
    // 0x8006F750: `rlwinm. r0,r5,0,0,0` tests the top bit of r5 (bit 0 is the MSB).
    if flags_b & 0x8000_0000 != 0 {
        return;
    }
    if flags_a & 0x1400_0000 == 0 {
        return;
    }

    // observed: `li r4,15` at `0x8006F768`, then `rlwinm. r0,r4,0,3,3` and
    // `bc 12,2` at `0x8006F764`/`0x8006F76C` skip the `li r4,7` only when the
    // `0x1000_0000` bit is *set*, so a set bit means the coarser `1/8` mask.
    let align_mask: u32 = if flags_a & 0x1000_0000 != 0 { 7 } else { 15 };
    // observed: `fctiwz` then `extsh`, then `andc` with the mask.
    let truncated = (value as i32) as i16 as u32;
    let aligned = (truncated & !align_mask) as i32;

    let delta = (read_f32(F32_TOLERANCE_8042BC78_F) + aligned as f32) - value;
    // observed: `bc 4,0` at `0x8006F7B8` skips the store unless `delta < 0`.
    if delta < 0.0 {
        let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
        MVec2::at(position).set_y(MVec2::at(position).y() + delta);
    }
}

// ---------------------------------------------------------------------------
// 0x8006F7E0 - align the point to the cell grid and latch the surface kind
// ---------------------------------------------------------------------------

/// Re-aligns the actor's stored height to the cell grid, then latches the
/// surface kind and its angle.
///
/// Sequence (observed):
/// 1. `delta` comes from the record at `+0x0C`: `[+8] / 4096.0` when the
///    record's mode word has bit `0` clear, else `[+0xC] / 4096.0`;
/// 2. the probe height becomes `[+0x14][1] + delta` and `0x80070BA0` classifies
///    it;
/// 3. when that probe reports bit `0` the body asks `0x80070C40` about the
///    cell corner `((int)x & 0xFFFF, (((int)-y & 0xFFF0) + 0x10) & 0xFFFF)`;
///    a `0x40` answer replaces the height with `(float)(-(int16)corner)` and
///    the flag word with that answer;
/// 4. a `0x40` flag arm then runs `0x80070BF0` for the surface kind, and the
///    body compares `height` with
///    `16 * trunc(height/16) - ([table].offset + fmod(x, 19.0) * [table].scale) - 0.1`.
///    If the height is below that limit the body returns `0`;
/// 5. otherwise, unless the caller's top bit (`0x80000000`) is set, the height is stored as
///    the same expression without the `0.1` subtraction, and the kind byte and
///    its `0x802EF570` angle go to `+0xC0`/`+0xC2`;
/// 6. `0x800706A0(this, kind)` runs and the body returns `0x0400_0000` for kind
///    `10`, else `0x0800_0000`.
///
/// # Original
/// - Ghidra: `FUN_8006f7e0` at `0x8006F7E0` (604 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006f7e0_FUN_8006f7e0.c`
/// - observed: `blr` at `0x8006FA38`, so the 604-byte size is the real extent.
/// - observed: the mode dispatch at `0x8006F828..0x8006F840` masks bit `0`
///   (`rlwinm. r0,r0,0,31,31`) and then compares it with `1`, so the `b
///   0x8006F888` arm is dead: every mode is `[+0x0C]`-record bit `0` clear or
///   set.
/// - observed: `bl 0x802E8614` at `0x8006F93C` with `f2` = the double at
///   `0x8042BC50` (`19.0`) and `frsp f3,f1` at `0x8006F944`, i.e. the original
///   reduces the x coordinate with a `19.0` modulus.
/// - observed: `lfsx f0,r4,r0` at `0x8006F96C` reads the table's `+0` word and
///   the two loads at `0x8006F95C`/`0x8006FD68` read its `+4` word.
/// - observed: `cror 2,1,2` at `0x8006F9A8` followed by `bne` at
///   `0x8006F9AC`: the body continues exactly when `height >= limit`.
///
/// # Arguments
/// - `this`: actor; `+0x0C` is the cell record, `+0x14` the position pointer,
///   `+0xEC` the layer byte, `+0xC0`/`+0xC2` the latched kind and angle.
/// - `flags`: caller word (`r4`); the top bit (`0x80000000`, `rlwinm. r0,r31,0,0,0`)
///   suppresses the position/kind store.
///
/// # Returns
/// `0x0400_0000` for surface kind `10`, `0x0800_0000` otherwise, or `0` when
/// the height is below the snap limit or the flags do not carry `0x40`.
///
/// # Safety
/// `this` must be live, its `+0x0C` record readable and its position pointer
/// writable.
///
/// # Confidence
/// medium - the branch tree, masks, table strides and stores are literal; the
/// names "cell record", "surface kind" and "angle" are `// inferred:` from the
/// callers (`0x8006EF40`, `0x8006FAA0`) and the `0x802EF3F0` table shape.
pub unsafe fn d_bc_check_head_saka(this: usize, flags: u32) -> u32 {
    let record = crate::game::layouts::DBc::at(this as usize).unk_c() as usize;
    let scale = read_f32(F32_CELL_SCALE_8042BC74_F);
    let mode = SBcSensorS::at(record).unk_0();
    let delta = if mode & 1 == 0 {
        (SBcSensorS::at(record).unk_8() as f32) / scale
    } else {
        (SBcSensorS::at(record).unk_c() as f32) / scale
    };

    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let x = MVec2::at(position).x();
    // observed: `fadds f30,f0,f31` at `0x8006F898`.
    let mut y = platform::fadds(MVec2::at(position).y() as f64, delta as f64);

    let mut code = call_f32x2_u32_F(FN_80070BA0_F, x, y, layer);
    if code & 1 != 0 {
        // observed: `rlwinm 0,16,31` and `rlwinm 0,16,27` + `addi 16` +
        // `rlwinm 0,16,31` at `0x8006F8D4..0x8006F8E0`.
        let word_x = (x as i32) as u32 & 0xFFFF;
        let word_y = ((((-y) as i32) as u32 & 0xFFF0) + 0x10) & 0xFFFF;
        let corner = platform::call3(FN_80070C40_F, word_x, word_y, layer);
        if corner & 0x40 != 0 {
            // observed: `extsh` + `neg` + the signed word-to-double idiom.
            y = -(((word_y as u16 as i16) as i32) as f32);
            code = corner;
        }
    }

    if code & 0x40 == 0 {
        return 0;
    }

    let kind_result = call_f32x2_u32_F(FN_80070BF0_F, x, y, layer);
    let kind = kind_result & 0xFF;
    let entry = TBL_802EF488_F + kind as usize * 8;
    let offset = read_f32(entry);
    let table_scale = crate::game::layouts::RecDBcCheckHeadSakaEntry::at(entry as usize).unk_4();
    // observed: `bl 0x802E8614` + `frsp` at `0x8006F93C`/`0x8006F944`.
    let reduced = call_f64x2_f64_F(
        FN_802E8614_F,
        x as f64,
        w92_read_f64(F64_19_8042BC50_F),
    ) as f32;
    // observed: `fctiwz` of `height * 0.0625f` at `0x8006F950`/`0x8006F960`.
    let sixteenths =
        platform::fmuls(y as f64, read_f32(F32_SIXTEENTH_8042BCAC_F) as f64) as i32;
    // observed: `fmuls f1,f3,f0` / `fadds f1,f0,f1` / `fneg f1,f1`, then
    // `fmuls f2,f2,f3` (16 * n, signed conversion) / `fadds f2,f2,f1`.
    let surface = platform::fadds(
        offset as f64,
        platform::fmuls(reduced as f64, table_scale as f64) as f64,
    );
    let snapped = platform::fadds(
        platform::fmuls(read_f32(F32_CELL_8042BC58_F) as f64, sixteenths as f32 as f64) as f64,
        -surface as f64,
    );
    let limit = platform::fsubs(snapped as f64, read_f32(F32_TOLERANCE_8042BC78_F) as f64);

    // observed: `cror 2,1,2` + `bne` at `0x8006F9A8`/`0x8006F9AC`.
    if !(y >= limit) {
        return 0;
    }

    // observed: `rlwinm. r0,r31,0,0,0` at `0x8006F9B0` tests the top bit
    // (`0x80000000`), not bit 0.
    if flags & 0x8000_0000 == 0 {
        // observed: `fsubs f0,f2,f31` at `0x8006F9B8` then the `stfs`.
        MVec2::at(position).set_y(platform::fsubs(snapped as f64, delta as f64));
        let angle = crate::game::layouts::GlbTbl802ef570FAt802ef570::at(TBL_802EF570_F as usize).unk_0(kind as usize);
        crate::game::layouts::DBc::at(this as usize).set_unk_c0(kind as u8);
        crate::game::layouts::DBc::at(this as usize).set_unk_c2(angle);
    }

    platform::call2(FN_800706A0_F, this as u32, kind_result);

    if kind == 10 {
        0x0400_0000
    } else {
        0x0800_0000
    }
}

// ---------------------------------------------------------------------------
// 0x8006FA40 - pick the direction from the height's sign
// ---------------------------------------------------------------------------

/// Clears the two low bits of the actor's `+0xE0` byte and applies one
/// direction's state word, choosing the direction from the sign of a height.
///
/// Sequence (observed):
/// 1. an empty `+0x10` record makes the body return `0`;
/// 2. `+0xE0` keeps its bits `2..7` (`& 0xFC`);
/// 3. the height is `[+0x1C][0]` when the caller passes a null pointer,
///    otherwise `*pointer`;
/// 4. `0x8006FAA0(this, height < 0.0, 0)` runs and its result is returned
///    through a tail branch.
///
/// # Original
/// - Ghidra: `FUN_8006fa40` at `0x8006FA40` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006fa40_FUN_8006fa40.c`
/// - observed: the early `blr` at `0x8006FA50` and the closing tail branch
///   `b 0x8006FAA0` at `0x8006FA90`; the `blr` at `0x8006FA94` is padding, so
///   the 84-byte `functions.tsv` entry is the real extent.
/// - observed: `rlwinm r0,r0,0,24,29` at `0x8006FA5C` is the `& 0xFC`.
/// - observed: `li r4,0` / `fcmpo` / `bc 4,0` / `li r4,1` at
///   `0x8006FA7C..0x8006FA88` build the `height < 0.0` flag, and `li r5,0`
///   supplies the mask.
///
/// # Arguments
/// - `this`: actor; `+0x10` the cell record pointer, `+0xE0` the state byte,
///   `+0x1C` the fallback height pointer.
/// - `height`: optional pointer (`r4`) to the height to test; `0` selects
///   `[+0x1C][0]`.
///
/// # Returns
/// Whatever [`d_bc_check_wall_common`] returns.
///
/// # Side effects
/// The `+0xE0` mask, plus everything [`d_bc_check_wall_common`] does.
///
/// # Safety
/// `this` must be live and `height`, when non-null, must point at a readable
/// `f32`.
///
/// # Confidence
/// high - the three gates and the tail branch are the whole function.
pub unsafe fn d_bc_check_wall(this: usize, height: usize) -> u32 {
    if crate::game::layouts::DBc::at(this as usize).unk_10() == 0 {
        return 0;
    }

    crate::game::layouts::DBc::at(this as usize).set_unk_e0(crate::game::layouts::DBc::at(this as usize).unk_e0() & 0xFC);

    let value = if height == 0 {
        MVec3::at(crate::game::layouts::DBc::at(this as usize).unk_1c() as usize).x()
    } else {
        read_f32(height)
    };

    // observed: `li r4,0` / `bc 4,0` / `li r4,1` at `0x8006FA7C`.
    let direction = if value < 0.0 { 1 } else { 0 };
    d_bc_check_wall_common(this, direction, 0)
}

// ---------------------------------------------------------------------------
// 0x8006FAA0 - apply one direction's state word
// ---------------------------------------------------------------------------

/// Starts one direction's cell step: resets the per-direction words, runs the
/// matching one-shot or marching probe, lets the `r12`-dispatched handler add
/// its own flags, and folds the result into the actor's `+0x88` word.
///
/// Sequence (observed):
/// 1. an empty `+0x10` record returns `0`;
/// 2. `mask |= [+0x10][0]`; the old `+0xB0 + 4*index` word is copied to
///    `+0xBA + index`, `+0xB8 + index` becomes `0x10`, the `+0xB0` word and the
///    `+0xC8` halfword are cleared;
/// 3. `mask & 1 == 0` runs `0x8006FBF0`, `mask & 1 == 1` runs `0x8006FCF0`;
/// 4. unless `mask` carries `0x4`, the `r12` descriptor `0x80355F20` is
///    dispatched through `0x802DCBFC(this, mask, index, 0.0f)` and a non-zero
///    answer replaces the result;
/// 5. the per-index byte of `0x8042BCB0` is tested against `+0xE0`: when
///    `+0xE0` has bit `0x80` the body stores `0x80` back and the shared mask
///    becomes `0x80 & ~0x80 = 0`; otherwise the stored byte is the table byte;
///    a non-zero test result clears the accumulated flags;
/// 6. the result keeps only `0x1FFF` and is spliced into `+0x88`, whose bits
///    `0..18` are preserved.
///
/// # Original
/// - Ghidra: `FUN_8006faa0` at `0x8006FAA0` (336 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006faa0_FUN_8006faa0.c`
/// - observed: `blr` at `0x8006FBEC`, so the 336-byte size is the real extent.
/// - observed: `stb r0,0xBA(r6)` with `r6 = this + index` and
///   `stw r0,0xB0(r7)` with `r7 = this + 4*index` at `0x8006FAE0..0x8006FB08`.
/// - observed: `stb r4,0xB8(r6)` with `r4 = 0x10` at `0x8006FB00`.
/// - observed: `bc 12,2` at `0x8006FB10` selects `0x8006FBF0` for `mask & 1 == 0`
///   and `cmpi cr0,5,r5,1` + `bc 12,2` at `0x8006FB14`/`0x8006FB18` selects
///   `0x8006FCF0` for `mask & 1 == 1`.
/// - observed: `rlwinm. r0,r29,0,29,29` at `0x8006FB4C` is the `0x4` gate, and
///   `lis r12,0x8035` / `addi r12,r12,0x5F20` at `0x8006FB54`/`0x8006FB68`
///   loads the descriptor for `0x802DCBFC`.
/// - observed: the `+0xE0` arm at `0x8006FB94..0x8006FBA4` stores the literal
///   `0x80` (`li r0,0x80` / `stb r0,0xE0(r30)`), so the following
///   `and r0,r0,r4` at `0x8006FBAC` always yields `0` in that arm. The Ghidra
///   export prints this arm as `e0 & ~(table | 0x80)`; the raw store is `0x80`.
/// - observed: `rlwinm r31,r31,0,19,31` + `rlwimi r0,r3,0,0,18` at
///   `0x8006FBBC`/`0x8006FBC4` splice the low 13 bits into `+0x88`.
///
/// # Arguments
/// - `this`: actor; `+0x10` the cell record, `+0x88` the accumulated word,
///   `+0xB0 + 4*index` the per-direction word, `+0xB8`/`+0xBA` the per-direction
///   bytes, `+0xC8` the halfword cleared here, `+0xE0` the state byte.
/// - `index`: direction index `0..3` (`r4`), also the `+0xB8`/`+0xBA` offset.
/// - `mask`: caller flags (`r5`); bit `0` selects the probe, bit `2` skips the
///   `r12` dispatch.
///
/// # Returns
/// The accumulated flags truncated to `0x1FFF`.
///
/// # Safety
/// `this` must be live; the `+0x10` record must be readable; the `r12`
/// descriptor cannot be supplied through `crate::platform`, so the dispatch
/// target's own arguments are only the visible `r3`/`r4`/`r5`.
///
/// # Confidence
/// medium - every mask, store and call is literal; the `0x80` store in step 5
/// is reproduced from the raw stream rather than the export, and the hidden
/// `r12` descriptor is modelled as its visible address.
pub unsafe fn d_bc_check_wall_common(this: usize, index: u32, mask: u32) -> u32 {
    let record = crate::game::layouts::DBc::at(this as usize).unk_10();
    if record == 0 {
        return 0;
    }
    let record = record as usize;

    let byte_slot = this + index as usize;
    let word_slot = this + index as usize * 4;
    let mut flags = SBcSensorS::at(record).unk_0() | mask;

    crate::game::layouts::RecDBcCheckWallCommonByteSlot::at(byte_slot as usize).set_unk_ba( crate::game::layouts::RecDBcCheckWallCommonWordSlot::at(word_slot as usize).unk_b0() as u8);
    crate::game::layouts::RecDBcCheckWallCommonByteSlot::at(byte_slot as usize).set_unk_b8( 0x10);
    crate::game::layouts::RecDBcCheckWallCommonWordSlot::at(word_slot as usize).set_unk_b0( 0);
    crate::game::layouts::DBc::at(this as usize).set_unk_c8(0);

    let mut result = 0u32;
    if flags & 1 == 0 {
        result = crate::platform::in_frame(0x8006_FBF0, || d_bc_check_wall_one(this, record, index, flags));
    } else if flags & 1 == 1 {
        result = crate::platform::in_frame(0x8006_FCF0, || d_bc_check_wall_many(this, record, index, flags));
    }

    if flags & 4 == 0 {
        // observed: r3 = this, r4 = flags, r5 = index, f1 = 0.0f and r12 = the
        // descriptor for `__ptmf_scall` (`0x802DCBFC`). The call helpers cannot
        // set r12, so resolve the member pointer here and call its target.
        let pmf = crate::runtime::cpp::Descriptor::new(PMF_80355F20_F as usize);
        let (target, receiver) = crate::runtime::cpp::ptmf_scall_target(this, pmf);
        let extra = call_f32_u32x3_F(target, 0.0, receiver as u32, flags, index);
        if extra != 0 {
            result = extra;
        }
    }

    let table_byte = crate::game::layouts::GlbTbl8042bcb0FAt8042bcb0::at(TBL_8042BCB0_F as usize).unk_0(index as usize);
    // `0x8006FB80..0x8006FBB0`: with bit 0x80 set, the byte loses 0x80 and the
    // table's bits (`nor r0,r4,0x80; and`); then the byte as it is now is tested
    // against the table byte.
    let flags_e0 = crate::game::layouts::DBc::at(this as usize).unk_e0();
    if flags_e0 & 0x80 != 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_e0(flags_e0 & !(table_byte | 0x80));
    }
    let kept = (crate::game::layouts::DBc::at(this as usize).unk_e0() & table_byte) as u32;
    if kept != 0 {
        result = 0;
    }

    let result = result & 0x1FFF;
    let old = crate::game::layouts::DBc::at(this as usize).unk_88();
    crate::game::layouts::DBc::at(this as usize).set_unk_88((old & 0xFFFF_E000) | result);
    result
}

// ---------------------------------------------------------------------------
// 0x8006FBF0 - one-shot probe at a single cell offset
// ---------------------------------------------------------------------------

/// Runs one `0x80070130` cell walk at the actor position offset by the record's
/// two `4096`-unit words, and adds the direction's `0x10` bit on a hit.
///
/// The x offset is `record[+4] / 4096.0`, except for direction `1`, where the
/// body shifts the point one whole cell the other way:
/// `-(1.0 + record[+4] / 4096.0)`. The y offset is always
/// `record[+8] / 4096.0`.
///
/// # Original
/// - Ghidra: `FUN_8006fbf0` at `0x8006FBF0` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006fbf0_FUN_8006fbf0.c`
/// - observed: `blr` at `0x8006FCE0`, so the 244-byte size is the real extent.
/// - observed: `cmpi cr0,5,r5,1` at `0x8006FBF8` and the two conversion blocks
///   at `0x8006FC0C..0x8006FC68`; the direction-`1` arm adds `1.0f`
///   (`lfs r0,-0x7418(r2)`) before the `fneg`.
/// - observed: `stfs f1,0x8(r1)` / `stfs f2,0xc(r1)` at `0x8006FCA8`/`0x8006FCB4`
///   are the two float arguments of the tail call.
/// - observed: `rlwinm. r0,r3,0,28,29` + `slw r0,r0,r31` + `or` at
///   `0x8006FCBC..0x8006FCCC` add `0x10 << index` when `0x8` or `0x4` is set.
///
/// # Arguments
/// - `this`: actor passed straight to `0x80070130`.
/// - `record`: the `+0x10` cell record; `+4` and `+8` are the two offsets.
/// - `index`: direction index (`r5`).
/// - `mask`: caller flags (`r6`), forwarded to `0x80070130`.
///
/// # Returns
/// The walk's flag word, plus `0x10 << index` when it reports `0x8` or `0x4`.
///
/// # Safety
/// `this` must be live and the record readable.
///
/// # Confidence
/// high - both conversion arms, the call and the bit merge are literal.
pub unsafe fn d_bc_check_wall_one(this: usize, record: usize, index: u32, mask: u32) -> u32 {
    let bc_sensor = SBcSensorS::at(record);
    let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let scale = read_f32(F32_CELL_SCALE_8042BC74_F);

    let dx = if index == 1 {
        -(read_f32(F32_ONE_8042BC68_F) + (bc_sensor.unk_4() as f32) / scale)
    } else {
        (bc_sensor.unk_4() as f32) / scale
    };
    let dy = (bc_sensor.unk_8() as f32) / scale;

    let x = MVec2::at(position).x() + dx;
    let y = MVec2::at(position).y() + dy;
    let result = call_f32x2_u32x3_F(FN_80070130_F, x, y, this as u32, mask, index);

    if result & 0xC != 0 {
        result | (16u32.wrapping_shl(index))
    } else {
        result
    }
}

// ---------------------------------------------------------------------------
// 0x8006FCF0 - march the offset across a cell
// ---------------------------------------------------------------------------

/// Walks `0x80070130` at every step of a cell-sized march and accumulates the
/// flag words.
///
/// Sequence (observed):
/// 1. the record's two words become `min/4096.0` and `max/4096.0` (the two
///    comparison arms load the same pair in swapped order); the march value
///    starts at the smaller one;
/// 2. the per-step second offset comes from `record[+0xC] / 4096.0` for
///    direction `0` and from `-(record[+0xC] + 0x1000) / 4096.0` otherwise;
/// 3. each pass probes at `(position.x + second, position.y + value)`, or-accumulates
///    the result, and clears the "all clear" latch when the result has neither
///    `0x8` nor `0x4`;
/// 4. `0x8006D120(max, &value)` advances the march; a non-zero answer ends it;
/// 5. when every pass reported a hit, `0x10 << index` is added.
///
/// # Original
/// - Ghidra: `FUN_8006fcf0` at `0x8006FCF0` (424 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006fcf0_FUN_8006fcf0.c`
/// - observed: `blr` at `0x8006FE94`, so the 424-byte size is the real extent.
/// - observed: the `bl 0x802DCD74` at `0x8006FD10` and the `bl 0x802DCDC0` at
///   `0x8006FE84` are the `__savegprlr` / `__restgprlr` stubs; `r28` is loaded
///   into `r3` before the restore, so the body's result is `r28`.
/// - observed: `cmp cr0,r7,r8` + `bc 4,0` at `0x8006FD2C`/`0x8006FD38` and the
///   two identical conversion blocks at `0x8006FD3C`/`0x8006FD74`.
/// - observed: `addi r0,r3,0x1000` + `neg r0,r0` at `0x8006FDDC`/`0x8006FDE4`
///   for the non-zero direction.
/// - observed: the loop head `0x8006FE04`, the `or r28,r28,r3` at
///   `0x8006FE38`, the `li r27,1`/`li r27,0` latch at `0x8006FE00`/`0x8006FE40`
///   and the `bc 12,2` back edge at `0x8006FE54`.
///
/// # Arguments
/// - `this`: actor; `+0x14` the position pointer.
/// - `record`: the `+0x10` cell record; `+4`/`+8` bound the march and `+0xC` is
///   the second offset.
/// - `index`: direction index (`r5`).
/// - `mask`: caller flags (`r6`), forwarded to `0x80070130`.
///
/// # Returns
/// The accumulated flags, plus `0x10 << index` when every pass hit.
///
/// # Safety
/// `this` must be live and the record readable.
///
/// # Confidence
/// medium - every conversion, mask and store is literal; the two arms are
/// folded into `min`/`max` because both compute the same pair, and the roles of
/// the record words are `// inferred:` from the two callers.
pub unsafe fn d_bc_check_wall_many(this: usize, record: usize, index: u32, mask: u32) -> u32 {
    let bc_sensor = SBcSensorS::at(record);
    let scale = read_f32(F32_CELL_SCALE_8042BC74_F);
    let word_a = bc_sensor.unk_4();
    let word_b = bc_sensor.unk_8();

    // observed: `cmp cr0,r7,r8` compares the two raw words, then each arm
    // converts the smaller one first.
    let (mut value, high) = if word_a < word_b {
        ((word_a as f32) / scale, (word_b as f32) / scale)
    } else {
        ((word_b as f32) / scale, (word_a as f32) / scale)
    };
    // The march advance writes `value` through its address.
    let value = crate::platform::GuestLocal::new(value);

    let second = if index == 0 {
        (bc_sensor.unk_c() as f32) / scale
    } else {
        let shifted = bc_sensor.unk_c()
            .wrapping_add(0x1000)
            .wrapping_neg();
        (shifted as f32) / scale
    };

    let mut accumulated = 0u32;
    let mut all_clear = true;
    loop {
        let position = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
        let x = MVec2::at(position).x() + second;
        let y = MVec2::at(position).y() + *value;
        let result = call_f32x2_u32x3_F(FN_80070130_F, x, y, this as u32, mask, index);
        accumulated |= result;
        if result & 0xC == 0 {
            all_clear = false;
        }
        if call_f32_ptr_u32_F(
            FN_8006D120_F,
            high,
            value.as_mut_ptr() as usize,
        ) != 0
        {
            break;
        }
    }

    if all_clear {
        accumulated |= 16u32.wrapping_shl(index);
    }
    accumulated
}

// ---------------------------------------------------------------------------
// 0x8006FEA0 - scan from the actor toward the point in 16-unit steps
// ---------------------------------------------------------------------------

/// Rejects a probe point that a flagged cell surface covers within `0.1` of the
/// line from the actor to the point.
///
/// Sequence (observed):
/// 1. `value` starts at the actor's x and the body loops while
///    `value != x` (plain float inequality, so an unordered compare loops);
/// 2. each pass probes `(value, y)` with `0x80070BA0` / `0x80070BF0`;
/// 3. when the flag word carries `0x20` or `0x40` the surface kind selects a
///    `(offset, scale)` pair from `0x802EF3F0`, or the mirrored `0x802EF488`
///    pair with a negated scale when `0x40` is the set bit;
/// 4. if `scale * (x - actor.x) < 0` the body builds the two 3-float points
///    `(actor.x, y, 0)` / `(x, y, 0)` and the 2x3 block
///    `(aligned, -(aligned_y + offset), 0)` /
///    `(16 + aligned, -(aligned_y + offset) - 16*scale, 0)`, measures them with
///    `0x802390D0` and returns `1` when the measurement is below `0.1`;
/// 5. `0x8015F470(&value, x, 16.0f)` advances the scan.
///
/// # Original
/// - Ghidra: `FUN_8006fea0` at `0x8006FEA0` (648 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8006fea0_FUN_8006fea0.c`
/// - observed: `blr` at `0x80070124`, so the 648-byte size is the real extent.
/// - observed: `bl 0x802DCD74` / `bl 0x802DCDC0` at `0x8006FEE0`/`0x80070114`
///   are the save/restore-GPR stubs; the result is `r3` from the two `li r3,1`
///   / `li r3,0` sites at `0x800700B8`/`0x800700DC`.
/// - observed: `fmr f29,f1` / `fmr f30,f2` at `0x8006FEF8`/`0x8006FF00` and
///   `lfs f28,-0x7408(r2)` / `lfs f27,-0x7428(r2)` at
///   `0x8006FF54`/`0x8006FF18`, so the body takes exactly two floats and the
///   `0.1f`/`16.0f` values are self-loaded, not inherited registers.
/// - observed: `fctiwz` of the scan value and `rlwinm 0,16,27` + `extsh` of the
///   x word, but only `rlwinm 0,16,27` of the y word, at
///   `0x80070014..0x8007002C`: the x word is read as a signed halfword while
///   the y word stays an unsigned `0xFFF0` multiple.
/// - observed: the loop head `0x800700D0` (`fcmpo` + `bne`), the `li r28,0` /
///   `li r27,1` at `0x8006FDFC`, and the two exit sites.
///
/// # Arguments
/// - `this`: actor; `+0x14` the position pointer and `+0xEC` the layer byte.
/// - `x`, `y`: the probe point (`f1`, `f2`); the scan runs from the actor's x to
///   `x` in `16.0f` steps, always at height `y`.
///
/// # Returns
/// `1` when a flagged surface within `0.1` of the scanned geometry is found,
/// `0` when the scan reaches `x`.
///
/// # Safety
/// `this` must be live and its position pointer readable.
///
/// # Confidence
/// medium - the loop, both tables, the masks and the two carried blocks are
/// literal; the meaning of the `0x802390D0` measurement is `// inferred:` from
/// the `0.1f` threshold and its use in `0x80070130`'s rejection step.
pub unsafe fn d_bc_check_cancel_wall(this: usize, x: f32, y: f32) -> u32 {
    let layer = crate::game::layouts::DBc::at(this as usize).unk_ec() as u32;
    let tolerance = read_f32(F32_TOLERANCE_8042BC78_F);
    let step = read_f32(F32_CELL_8042BC58_F);

    let origin = crate::game::layouts::DBc::at(this as usize).unk_14() as usize;
    let origin_x = MVec2::at(origin).x();
    // observed: the second point block is built once from the entry-time x and
    // the entry-time `y` (`stfs` at `0x8006FF34`..`0x8006FF48`).
    let points = crate::platform::GuestLocal::new( [origin_x, y, 0.0f32, x, y, 0.0f32]);

    let mut value = crate::platform::GuestLocal::new( origin_x);
    while *value != x {
        let flags = call_f32x2_u32_F(FN_80070BA0_F, *value, y, layer);
        let kind_result = call_f32x2_u32_F(FN_80070BF0_F, *value, y, layer);

        if flags & 0x60 != 0 {
            let kind = (kind_result & 0xFF) as usize;
            let mut entry = TBL_802EF3F0_F + kind * 8;
            let mut scale = crate::game::layouts::RecDBcCheckCancelWallEntry::at(entry as usize).unk_4();
            if flags & 0x40 != 0 {
                entry = TBL_802EF488_F + kind * 8;
                scale = -crate::game::layouts::RecDBcCheckCancelWallEntry::at(entry as usize).unk_4();
            }

            // observed: `fsubs f0,f1,f0` + `fmuls` + `fcmpo` + `bc 4,0` at
            // `0x8006FFC4..0x8006FFD0`, where `f1` is the caller's x and `f0`
            // is the *entry-time* actor x spilled at `0x3C` in the prologue.
            if scale * (x - origin_x) < 0.0 {
                let offset = read_f32(entry);
                let table_scale = crate::game::layouts::RecDBcCheckCancelWallEntry::at(entry as usize).unk_4();
                // observed: `rlwinm 0,16,27` + `extsh` for the x word and
                // `rlwinm 0,16,27` alone for the y word.
                let word_x = ((*value as i32) as u32) & 0xFFF0;
                let word_y = (((-y) as i32) as u32) & 0xFFF0;
                let aligned_x = (word_x as u16 as i16) as f32;
                let aligned_y = word_y as f32;
                let carried = -(aligned_y + offset);
                let block = crate::platform::GuestLocal::new( [
                    aligned_x,
                    carried,
                    0.0f32,
                    step + aligned_x,
                    carried - step * table_scale,
                    0.0f32,
                ]);
                let measured = call_u32x4_f32_F(
                    FN_802390D0_F,
                    points.as_ptr() as usize,
                    block.as_ptr() as usize,
                    0,
                    0,
                );
                // observed: `fcmpo` + `bc 4,1` at `0x800700B0`/`0x800700B4`.
                if !(tolerance <= measured) {
                    return 1;
                }
            }
        }

        call_move_f32((value.as_mut_ptr() as *mut f32) as usize, x, step);
    }

    0
}
}


// Transcribed bodies for dBc_c, dRc_c, dBaseActor_c and daPyMng_c.
//
// Every address is literal from the listing (`node tools/disasm-ppc.js`).
// `r13 = 0x8042F680` and `r2 = 0x80433080` throughout; each SDA/SDA2 address
// below is that base plus the signed 16-bit offset in the instruction.
// ===========================================================================
// dBc_c (terrain collision) -> src/stage/bc.rs
// ===========================================================================

/// Resets the collision state: the hit words and bytes, the two wall-check
/// records' defaults and the three floats at `+0x20..+0x28`.
///
/// # Original
/// - Address: `0x8006D000`, 140 B
/// - dBc_c::clear
/// - observed: `lha` of `0x802EF55C` and `0x802EF584` stored with `sth` at
///   `+0xBE`/`+0xC2`; `bl 0x8006D440` with `r3 = this`; `lfs r2-0x7440`
///   (`0x8042BC40`) stored at `+0x20`, `+0x24`, `+0x28`.
///
/// # Confidence
/// high - every store, its order and the one call are literal.
pub unsafe fn d_bc_clear(this: usize) {
    let first = crate::platform::read_u16(0x802E_F55C);
    let second = crate::platform::read_u16(0x802E_F584);
    crate::game::layouts::DBc::at(this as usize).set_unk_88(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_bd(10);
    crate::game::layouts::DBc::at(this as usize).set_unk_be(first);
    crate::game::layouts::DBc::at(this as usize).set_unk_c0(10);
    crate::game::layouts::DBc::at(this as usize).set_unk_c2(second);
    crate::game::layouts::DBc::at(this as usize).set_unk_c8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_e2(2);
    crate::game::layouts::DBc::at(this as usize).set_unk_a4(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_ac(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_b8(0);
    crate::game::layouts::DBc::at(this as usize).set_unk_b9(0);
    // The 20-byte leaf that resets the bytes at `+0xE0`/`+0xE1`.
    crate::platform::call1(0x8006_D440, this as u32);
    let zero = crate::platform::read_f32(0x8042_BC40); // r2-0x7440
    crate::game::layouts::DBc::at(this as usize).set_unk_20(zero);
    crate::game::layouts::DBc::at(this as usize).set_unk_24(zero);
    crate::game::layouts::DBc::at(this as usize).set_unk_28(zero);
}

/// The normal tile attribute handler: does nothing.
///
/// # Original
/// - Address: `0x8006EE90`, 4 B
/// - dBc_c::_attrNormal
/// - observed: the single word `blr`.
///
/// # Confidence
/// high - one `blr`.
pub unsafe fn d_bc_attr_normal(_this: usize) {}

/// The swamp tile attribute: unless the `+0x08` record's word has bit
/// `0x1000`, and when the `+0x1C` vector's y is `<= 0.0`, sets `+0x24` to the
/// `0x8042BCA0` constant.
///
/// # Original
/// - Address: `0x8006EEA0`, 52 B
/// - dBc_c::_attrNuma
/// - observed: `rlwinm. r0,r0,0,19,19` + `bnelr`; `lfs r2-0x7440`
///   (`0x8042BC40`), `fcmpo` + `cror 2,0,2` + `bnelr` (returns unless
///   `y <= 0.0`, so a NaN returns); `lfs r2-0x73E0` (`0x8042BCA0`) stored at
///   `+0x24`.
///
/// # Confidence
/// high - two tests and one store, all literal.
pub unsafe fn d_bc_attr_numa(this: usize) {
    let record = crate::game::layouts::DBc::at(this as usize).unk_8() as usize;
    if SBcSensorS::at(record).unk_0() & 0x1000 != 0 {
        return;
    }
    let vector = crate::game::layouts::DBc::at(this as usize).unk_1c() as usize;
    let zero = crate::platform::read_f32(0x8042_BC40); // r2-0x7440
    let y = crate::game::layouts::RecDBcAttrNumaVector::at(vector as usize).unk_4();
    if !(y <= zero) {
        return;
    }
    crate::game::layouts::DBc::at(this as usize).set_unk_24(crate::platform::read_f32(0x8042_BCA0)); // r2-0x73E0
}

/// The right-slope attribute: stores one of two constants at `+0x20`, picked
/// by bit `1` of the `+0x94` word.
///
/// # Original
/// - Address: `0x8006EEE0`, 36 B
/// - dBc_c::_attrRight
/// - observed: `rlwinm. r0,r0,0,31,31`; set: `lfs r2-0x7418` (`0x8042BC68`);
///   clear: `lfs r2-0x73F4` (`0x8042BC8C`); both `stfs` to `+0x20`.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_bc_attr_right(this: usize) {
    if crate::game::layouts::DBc::at(this as usize).unk_94() & 1 != 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_20(crate::platform::read_f32(0x8042_BC68)); // r2-0x7418
    } else {
        crate::game::layouts::DBc::at(this as usize).set_unk_20(crate::platform::read_f32(0x8042_BC8C)); // r2-0x73F4
    }
}

/// The left-slope attribute: stores one of two constants at `+0x20`, picked
/// by bit `1` of the `+0x94` word.
///
/// # Original
/// - Address: `0x8006EF10`, 36 B
/// - dBc_c::_attrLeft
/// - observed: `rlwinm. r0,r0,0,31,31`; set: `lfs r2-0x73DC` (`0x8042BCA4`);
///   clear: `lfs r2-0x73D8` (`0x8042BCA8`); both `stfs` to `+0x20`.
///
/// # Confidence
/// high - literal.
pub unsafe fn d_bc_attr_left(this: usize) {
    if crate::game::layouts::DBc::at(this as usize).unk_94() & 1 != 0 {
        crate::game::layouts::DBc::at(this as usize).set_unk_20(crate::platform::read_f32(0x8042_BCA4)); // r2-0x73DC
    } else {
        crate::game::layouts::DBc::at(this as usize).set_unk_20(crate::platform::read_f32(0x8042_BCA8)); // r2-0x73D8
    }
}

/// Selects the three object background-check member functions: copies the
/// 12-byte member-function pointer `index` of each of the tables
/// `0x8030F364`, `0x8030F388` and `0x8030F3AC` to `0x80355F08`,
/// `0x80355F14` and `0x80355F20`.
///
/// # Original
/// - Address: `0x80072D00`, 164 B
/// - dBc_c::setObjBgCheckFunc
/// - observed: `lis/addi r4 = 0x8030F288`, `mulli r5,r3,12`, tables at
///   `r4 + 0xDC`, `+0x100`, `+0x124`; destination `lis/addi r29 = 0x80355F08`.
///   All nine loads come before the nine stores; the stores run in the order
///   below.
///
/// # Confidence
/// high - every load, store and offset is literal.
pub unsafe fn d_bc_set_obj_bg_check_func(index: u32) {
    let offset = index.wrapping_mul(12);
    let first = 0x8030_F364u32.wrapping_add(offset) as usize;
    let second = 0x8030_F388u32.wrapping_add(offset) as usize;
    let third = 0x8030_F3ACu32.wrapping_add(offset) as usize;
    let b0 = crate::platform::read_u32(second);
    let c0 = crate::platform::read_u32(third);
    let a0 = crate::platform::read_u32(first);
    let a1 = crate::game::layouts::RecDBcSetObjBgCheckFuncFirst::at(first as usize).unk_4();
    let a2 = crate::game::layouts::RecDBcSetObjBgCheckFuncFirst::at(first as usize).unk_8();
    let b1 = crate::game::layouts::RecDBcSetObjBgCheckFuncSecond::at(second as usize).unk_4();
    let b2 = crate::game::layouts::RecDBcSetObjBgCheckFuncSecond::at(second as usize).unk_8();
    let c1 = crate::game::layouts::RecDBcSetObjBgCheckFuncThird::at(third as usize).unk_4();
    let c2 = crate::game::layouts::RecDBcSetObjBgCheckFuncThird::at(third as usize).unk_8();
    crate::platform::write_u32(0x8035_5F08, a0);
    crate::platform::write_u32(0x8035_5F0C, a1);
    crate::platform::write_u32(0x8035_5F10, a2);
    crate::platform::write_u32(0x8035_5F14, b0);
    crate::platform::write_u32(0x8035_5F18, b1);
    crate::platform::write_u32(0x8035_5F1C, b2);
    crate::platform::write_u32(0x8035_5F20, c0);
    crate::platform::write_u32(0x8035_5F24, c1);
    crate::platform::write_u32(0x8035_5F28, c2);
}

/// Runs the foot check `0x80073670` at x offset `0.0`, then (if it found
/// nothing) at `+step` and `-step`, where `step` is the float at
/// `*(0x80429DD0) + 0x8FEA0`; returns the last result.
///
/// # Original
/// - Address: `0x80073210`, 128 B
/// - dBc_c::_checkObjFootLoop
/// - observed: `lfs f1,r2-0x7440` (`0x8042BC40`) before the first call;
///   `lwz r5,-0x58B0(r13)` (`0x80429DD0`), `addis r5,r5,9`,
///   `lfs f1,-0x160(r5)`, then the same with `fneg`. Each call gets
///   `r3 = this`, `r4 = arg`, `f1`; `0x80073670` reads no other argument
///   register (it sets `r5` before using it).
///
/// # Confidence
/// high - three literal calls and two literal tests.
pub unsafe fn d_bc_check_obj_foot_loop(this: usize, arg: u32) -> u32 {
    let check = crate::platform::guest_fn!(0x8007_3670, fn(u32, u32, f32) -> u32);
    let mut result = check(this as u32, arg, crate::platform::read_f32(0x8042_BC40)); // r2-0x7440
    if result == 0 {
        let base = crate::platform::read_u32(0x8042_9DD0); // r13-0x58B0
        let step = crate::platform::read_f32(base.wrapping_add(0x9_0000).wrapping_sub(0x160) as usize);
        result = check(this as u32, arg, step);
    }
    if result == 0 {
        let base = crate::platform::read_u32(0x8042_9DD0); // r13-0x58B0
        let step = crate::platform::read_f32(base.wrapping_add(0x9_0000).wrapping_sub(0x160) as usize);
        result = check(this as u32, arg, -step);
    }
    result
}

