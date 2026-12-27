//! `dGameCom`: 49 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DatW62ColorRows, DatW75ColorTableA, DatW75ColorTableB, DatW88Tbl802f0b0c, DatW94BColourA, DatW94BColourB, RecDGameComOffMultiCourseClearEntry, RecDGameComPlayerEnterCheckOwner, RecDGameComSetMultiCourseClearEntry, RecDGameComSetRandomArrayBytes};
use crate::game::layouts::{RecDGameComSetSoftLightBoss, RecDGameComSetSoftLightEnemy, RecDGameComSetSoftLightMap, RecDGameComSetSoftLightMapObj, RecDGameComSetSoftLightPlayer};
use crate::game::layouts::{GameStopOwner, GxColorS10, Point2, SpriteRange};
use crate::game::layouts::{
    Bmdl, DBgParameter, DHbmManage, DInfo, DProfile2b9, DRemoconMng, DRemoconMngDConnect, DSaveMng,
    DfukidashiInfo, DfukidashiManager, GXRenderModeObj, LytMaterial,
};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B3100
// ---------------------------------------------------------------------------

/// Tests whether two two-float rectangles overlap.
///
/// Each rectangle is a `[x, y]` pair. The helper first normalises each
/// axis with the same two compares the display uses for its min/max pair,
/// so the inputs may arrive with either corner first. Callers in this
/// module pass cell and section-5 rectangles; the first argument the
/// shipped binary passes by value is ignored (see
/// [`bg_unit_collision_scan`]).
///
/// # Original
/// - Ghidra: `FUN_800b3100` at `0x800B3100` (468 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3100_FUN_800b3100.c`
/// - observed: per axis, `min` then `max`; x overlap when
///   `b_min <= a_max` and `a_min <= b_max` and the nested
///   `(b_min < a_min || a_max < b_min) / (a_min < b_min || b_max < a_min)`
///   guard holds; y overlap the same way.
///
/// # Arguments
/// - `a_first`: address of the first `[x, y]` pair.
/// - `a_second`: address of the second `[x, y]` pair.
/// - `b_first`: address of the third `[x, y]` pair.
/// - `b_second`: address of the fourth `[x, y]` pair.
///
/// # Returns
/// `1` when both axes overlap, `0` otherwise.
///
/// # Side effects
/// None.
///
/// # Safety
/// Each of the four addresses must point at two readable floats.
///
/// # Confidence
/// high - every compare and branch is a literal transcription of the
/// export; the rectangle roles are inferred from the call sites.
pub unsafe fn d_game_com_check_rectangle_overlap(
    a_first: usize,
    a_second: usize,
    b_first: usize,
    b_second: usize,) -> u32 {
    let a_first_view = Point2::at(a_first);
    let a_second_view = Point2::at(a_second);
    let b_first_view = Point2::at(b_first);
    let b_second_view = Point2::at(b_second);
    // observed: each axis is reduced to min/max with two compares.
    let mut a_x_min = a_second_view.x();
    if a_first_view.x() < a_second_view.x() {
        a_x_min = a_first_view.x();
    }
    let mut a_x_max = a_second_view.x();
    if a_second_view.x() < a_first_view.x() {
        a_x_max = a_first_view.x();
    }
    let mut a_y_min = a_second_view.y();
    if a_first_view.y() < a_second_view.y() {
        a_y_min = a_first_view.y();
    }
    let mut a_y_max = a_second_view.y();
    if a_second_view.y() < a_first_view.y() {
        a_y_max = a_first_view.y();
    }
    let mut b_x_min = b_second_view.x();
    if b_first_view.x() < b_second_view.x() {
        b_x_min = b_first_view.x();
    }
    let mut b_x_max = b_second_view.x();
    if b_second_view.x() < b_first_view.x() {
        b_x_max = b_first_view.x();
    }
    let mut b_y_min = b_second_view.y();
    if b_first_view.y() < b_second_view.y() {
        b_y_min = b_first_view.y();
    }
    let mut b_y_max = b_second_view.y();
    if b_second_view.y() < b_first_view.y() {
        b_y_max = b_first_view.y();
    }
    // observed: the x test, kept as the shipped nested condition.
    let x_overlap = if b_x_min <= a_x_max {
        if a_x_min <= b_x_max {
            if b_x_min < a_x_min || a_x_max < b_x_min {
                if a_x_min < b_x_min || b_x_max < a_x_min {
                    false
                } else {
                    true
                }
            } else {
                true
            }
        } else {
            false
        }
    } else {
        false
    };
    if x_overlap {
        if b_y_min <= a_y_max {
            if a_y_min <= b_y_max {
                if b_y_min < a_y_min || a_y_max < b_y_min {
                    if a_y_min < b_y_min || b_y_max < a_y_min {
                        0
                    } else {
                        1
                    }
                } else {
                    1
                }
            } else {
                0
            }
        } else {
            0
        }
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// 0x800B4710
// ---------------------------------------------------------------------------

/// Tests whether a course-manager word is `3` under the slot-release check.
///
/// # Original
/// - Ghidra: `FUN_800b4710` at `0x800B4710` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4710_FUN_800b4710.c`
/// - observed: `countLeadingZeros(*(int *)(*(int *)(r13 + -0x5704) +
///   index * 4 + 900) + -3) >> 5` (the `+900` is decimal, i.e. `+0x384`).
///
/// # Arguments
/// - `index`: word index into the `+0x384` table of the course manager.
///
/// # Returns
/// The leading-zero count of `(word - 3)` shifted right by 5 (`1` exactly
/// when the word is `3` and `0` otherwise in the callers' use).
///
/// # Side effects
/// None.
///
/// # Safety
/// `*(r13 - 0x5704)` must point at a readable course manager and
/// `manager + index * 4 + 0x384` must be readable.
///
/// # Confidence
/// high - the address arithmetic and the `countLeadingZeros` / `>> 5`
/// idiom are literal; `leading_zeros` is the same 32-bit count.
pub unsafe fn d_game_com_player_enter_check(index: u32) -> u32 {
    let owner = read_u32(G_STAGE_SLOT_OWNER) as usize;
    let word = RecDGameComPlayerEnterCheckOwner::at(owner + index as usize * 0x4).unk_0_by_1(DInfo::OFFSET_UNK_384);
    word.wrapping_sub(3).leading_zeros() >> 5
}

// ---------------------------------------------------------------------------
// 0x800B4FB0
// ---------------------------------------------------------------------------

/// Raises one course tile-table entry to at least the given value.
///
/// # Original
/// - Ghidra: `FUN_800b4fb0` at `0x800B4FB0` (144 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4fb0_FUN_800b4fb0.c`
/// - observed: returns early when `G_COURSE_MODE & 0x10` is clear;
///   clamps `manager + 0x3E4` to `[0, 10]` and `manager + 1000`
///   (`+0x3E8`) to `[0, 9]`, uses `idx = b + a * 10` and the entry
///   `manager + idx * 8`; writes to `+0x404` when mode bit `0x40` is set
///   else `+0x774`, but only when the new value is larger.
///
/// # Arguments
/// - `value`: the value to store when it exceeds the current entry.
///
/// # Side effects
/// Writes one word of the strided tile tables cleared by
/// [`course_manager_clear_tile_lists`]; no write when mode bit `0x10` is
/// clear or when `value` does not exceed the entry.
///
/// # Safety
/// `*(r13 - 0x5704)` must point at a live course manager; the entry at
/// `manager + idx * 8 + 0x404` (or `+ 0x774`) must be writable.
///
/// # Confidence
/// medium - the gate, clamps and store are literal; the roles of the
/// `+0x3E4` / `+0x3E8` indices and of the two tables are inferred from
/// [`course_manager_clear_tile_lists`].
pub unsafe fn d_game_com_set_multi_course_clear(value: i32) {
    if read_u32(G_COURSE_MODE) & 0x10 == 0 {
        return;
    }
    // observed: `manager = *(r13 - 0x5704)`; clamp +0x3E4 to [0, 10],
    // +1000 to [0, 9]; idx = b + a * 10; entry = manager + idx * 8.
    let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
    let mut a = DInfo::at(manager).unk_3e4();
    if a < 0 {
        a = 0;
    }
    if a > 10 {
        a = 10;
    }
    let mut b = DInfo::at(manager).unk_3e8();
    if b < 0 {
        b = 0;
    }
    if b > 9 {
        b = 9;
    }
    let idx = b + a * 10;
    let entry = manager + idx as usize * 8;
    if read_u32(G_COURSE_MODE) & 0x40 != 0 {
        if value <= RecDGameComSetMultiCourseClearEntry::at(entry).unk_0_by_1_i32(DInfo::OFFSET_UNK_404) {
            return;
        }
        RecDGameComSetMultiCourseClearEntry::at(entry).set_unk_0_by_1(DInfo::OFFSET_UNK_404, value as u32);
    } else {
        if value <= RecDGameComSetMultiCourseClearEntry::at(entry).unk_0_by_1_i32(DInfo::OFFSET_UNK_774) {
            return;
        }
        RecDGameComSetMultiCourseClearEntry::at(entry).set_unk_0_by_1(DInfo::OFFSET_UNK_774, value as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800B5040
// ---------------------------------------------------------------------------

/// Drops one course tile-table entry by one.
///
/// # Original
/// - Ghidra: `FUN_800b5040` at `0x800B5040` (168 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5040_FUN_800b5040.c`
/// - observed: same mode-`0x10` gate and the same clamped index as
///   [`d_game_com_set_multi_course_clear`]; reads `+0x404` (mode bit `0x40`) or `+0x774`,
///   returns unless the value is `1` or `3`, then stores `value - 1`.
///
/// # Arguments
/// None.
///
/// # Side effects
/// Decrements the selected tile-table entry by one when it is `1` or `3`;
/// no write while mode bit `0x10` is clear.
///
/// # Safety
/// `*(r13 - 0x5704)` must point at a live course manager; the selected
/// entry must be writable.
///
/// # Confidence
/// medium - the gate, clamps and `1` / `3` test are literal; the table
/// roles are inferred as in [`d_game_com_set_multi_course_clear`].
pub unsafe fn d_game_com_off_multi_course_clear() {
    if read_u32(G_COURSE_MODE) & 0x10 == 0 {
        return;
    }
    let manager = read_u32(G_STAGE_SLOT_OWNER) as usize;
    let mut a = DInfo::at(manager).unk_3e4();
    if a < 0 {
        a = 0;
    }
    if a > 10 {
        a = 10;
    }
    let mut b = DInfo::at(manager).unk_3e8();
    if b < 0 {
        b = 0;
    }
    if b > 9 {
        b = 9;
    }
    let idx = b + a * 10;
    let entry = manager + idx as usize * 8;
    if read_u32(G_COURSE_MODE) & 0x40 != 0 {
        let current = RecDGameComOffMultiCourseClearEntry::at(entry).unk_0_by_1_i32(DInfo::OFFSET_UNK_404);
        if current != 1 && current != 3 {
            return;
        }
        RecDGameComOffMultiCourseClearEntry::at(entry).set_unk_0_by_1(DInfo::OFFSET_UNK_404, current.wrapping_sub(1) as u32);
    } else {
        let current = RecDGameComOffMultiCourseClearEntry::at(entry).unk_0_by_1_i32(DInfo::OFFSET_UNK_774);
        if current != 1 && current != 3 {
            return;
        }
        RecDGameComOffMultiCourseClearEntry::at(entry).set_unk_0_by_1(DInfo::OFFSET_UNK_774, current.wrapping_sub(1) as u32);
    }
}

// ---------------------------------------------------------------------------
// 0x800B2E70
// ---------------------------------------------------------------------------

/// Ends a stage transition by rebuilding the resource list and notifying the
/// scene.
///
/// # Original
/// - Ghidra: `FUN_800b2e70` at `0x800B2E70` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2e70_FUN_800b2e70.c`
/// - observed: `uVar1 = FUN_800d9760(); FUN_800b2eb0(); FUN_80161380(uVar1);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Runs the three callees in order.
///
/// # Safety
/// All three addresses must be callable; the first result is forwarded as the
/// third call's only argument.
///
/// # Confidence
/// high - the call order and the forwarded value are literal.
pub unsafe fn d_game_com_init_random_seed() {
    let value = platform::call1(0x800D_9760, 0);
    // observed: 0x800B2EB0 stores r3, which still holds 0x800D9760's result.
    platform::call1(0x800B_2EB0, value);
    platform::call1(0x8016_1380, value);
}

// ---------------------------------------------------------------------------
// 0x800B2F10
// ---------------------------------------------------------------------------

/// Scales one value by the current transition factor.
///
/// # Original
/// - Ghidra: `FUN_800b2f10` at `0x800B2F10` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2f10_FUN_800b2f10.c`
/// - observed: `dVar1 = (double)FUN_80161490(unaff_r13 + -0x573c);` and
///   `return (double)(float)(param_1 * dVar1);`. The `ldexpf` blocks are the
///   compiler's paired-single scaling, not program logic.
///
/// # Arguments
/// - `value`: value to scale.
///
/// # Returns
/// `value * factor`, rounded through `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x80161490` must accept the address `r13-0x573c` and return a float.
///
/// # Confidence
/// medium - the multiply and the single-float rounding are literal; the factor
/// is read through a call whose return type is inferred from the use.
pub unsafe fn d_game_com_rnd_f(value: f64) -> f64 {
    // `0x80161490` returns its value in `f1`, not `r3`.
    let factor = crate::resource::registry::c_random_get_random_f_by_asm(W50_F_SCALE_RECORD);
    ((value * factor as f64) as f32) as f64
}

// ---------------------------------------------------------------------------
// 0x800B2FB0
// ---------------------------------------------------------------------------

/// Releases the transition objects and clears the two transition flags.
///
/// # Original
/// - Ghidra: `FUN_800b2fb0` at `0x800B2FB0` (68 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2fb0_FUN_800b2fb0.c`
/// - observed: `FUN_800e02d0(*(r13 - 0x5640)); FUN_800bb400(*(r13 - 0x5704));`
///   then the three zero-argument calls, then the two byte clears at
///   `r13-0x5508` and `r13-0x5500`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Releases two objects, runs three helpers and clears two global bytes.
///
/// # Safety
/// The two `r13` words must be null or valid for their callees.
///
/// # Confidence
/// high - both object calls, the three helpers and the two stores are literal.
pub unsafe fn d_game_com_init_game() {
    platform::call1(0x800E_02D0, read_u32(W50_G_SCENE_A));
    platform::call1(0x800B_B400, read_u32(W50_G_SCENE_B));
    platform::call0(0x8005_EA60);
    platform::call0(0x8010_2790);
    platform::call0(0x8006_9510);
    write_u8(W50_G_FLAG_A, 0);
    write_u8(W50_G_FLAG_B, 0);
}

// ---------------------------------------------------------------------------
// 0x800B30C0
// ---------------------------------------------------------------------------

/// Returns the camera x plus its step scaled by the scroll factor.
///
/// # Original
/// - Ghidra: `FUN_800b30c0` at `0x800B30C0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b30c0_FUN_800b30c0.c`
/// - observed: `*(float *)(*(int *)(r13 - 0x5880) + 0x38) +
///   *(float *)(*(int *)(r13 - 0x5880) + 0x40) * *(float *)(r2 - 0x6b08)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The interpolated x coordinate as a double.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// The camera object and the small-data float must be readable.
///
/// # Confidence
/// high - the two loads, the multiply and the add are literal.
pub unsafe fn d_game_com_get_disp_center_x() -> f64 {
    let camera = DBgParameter::at(read_u32(W50_G_CAMERA) as usize);
    let step = read_f32(W50_F_CAMERA_STEP);
    (camera.x() + camera.width() * step) as f64
}

// ---------------------------------------------------------------------------
// 0x800B30E0
// ---------------------------------------------------------------------------

/// Returns the camera z minus its step scaled by the scroll factor.
///
/// # Original
/// - Ghidra: `FUN_800b30e0` at `0x800B30E0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b30e0_FUN_800b30e0.c`
/// - observed: `*(float *)(*(int *)(r13 - 0x5880) + 0x3c) -
///   *(float *)(*(int *)(r13 - 0x5880) + 0x44) * *(float *)(r2 - 0x6b08)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The interpolated z coordinate as a double.
///
/// # Side effects
/// None; reads only.
///
/// # Safety
/// The camera object and the small-data float must be readable.
///
/// # Confidence
/// high - the two loads, the multiply and the subtract are literal.
pub unsafe fn d_game_com_get_disp_center_y() -> f64 {
    let camera = DBgParameter::at(read_u32(W50_G_CAMERA) as usize);
    let step = read_f32(W50_F_CAMERA_STEP);
    (camera.y() - camera.height() * step) as f64
}

// ---------------------------------------------------------------------------
// 0x800B3540
// ---------------------------------------------------------------------------

/// Draws one message-text row with a colour picked from the `0x80354E60` table.
///
/// Row `0xFFFFFFFF` means "no row" and uses colour slot `4`; rows `0..3` are
/// looked up as words in the table. Any other row is ignored. The body then
/// draws through `0x8010CFA0` when `alternate` is non-zero, otherwise through
/// `0x8010CEF0`.
///
/// # Original
/// - Ghidra: `FUN_800b3540` at `0x800B3540` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3540_FUN_800b3540.c`
/// - observed: `if (param_3 == 0xffffffff) { uVar1 = 4; }` and
///   `uVar1 = (&DAT_80354e60)[param_3];`, followed by the two four-argument
///   draw calls with `*(undefined4 *)(unaff_r13 + -0x53b0)` as the object.
///
/// # Arguments
/// - `text_a`, `text_b`: the two text arguments forwarded to the draw call.
/// - `row`: colour-row selector, `0xFFFFFFFF` for the fallback row.
/// - `alternate`: selects `0x8010CFA0` (non-zero) or `0x8010CEF0` (zero).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits one text draw into the shared text object.
///
/// # Safety
/// The text object at [`W62_TEXT_OBJECT`] must be live and the draw callee
/// must accept the four original arguments.
///
/// # Confidence
/// high - the sentinel, the table lookup and the two forwarding calls are
/// literal.
pub unsafe fn d_game_com_create_small_score(text_a: u32, text_b: u32, row: u32, alternate: i32) {
    let colour = if row == 0xFFFF_FFFF {
        4
    } else {
        if row > 3 {
            return;
        }
        DatW62ColorRows::at(W62_COLOR_ROWS).unk_0_by_4(row as usize)
    };
    let object = read_u32(W62_TEXT_OBJECT);
    if alternate != 0 {
        platform::call4(W62_DRAW_TEXT_ALT, object, text_a, text_b, colour);
    } else {
        platform::call4(W62_DRAW_TEXT, object, text_a, text_b, colour);
    }
}

// ---------------------------------------------------------------------------
// 0x800B35B0
// ---------------------------------------------------------------------------

/// Draws one text row through the plain text entry point with fixed colour `0`.
///
/// # Original
/// - Ghidra: `FUN_800b35b0` at `0x800B35B0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b35b0_FUN_800b35b0.c`
/// - observed: `FUN_8010cef0(*(undefined4 *)(unaff_r13 + -0x53b0),param_1,0x14,0);`.
///
/// # Arguments
/// - `text`: text argument forwarded unchanged.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Emits one text draw; the `0x14`/`0` pair is literal.
///
/// # Safety
/// Same requirements as [`d_game_com_create_small_score`].
///
/// # Confidence
/// high - the call and its two constants are literal.
pub unsafe fn d_game_com_create_small_all1up(text: u32) {
    platform::call4(W62_DRAW_TEXT, read_u32(W62_TEXT_OBJECT), text, 0x14, 0);
}

// ---------------------------------------------------------------------------
// 0x800B3600
// ---------------------------------------------------------------------------

/// Starts or restarts one actor after checking the scene's four active slots.
///
/// The function first bails out while the freeze word is non-zero. A non-zero
/// [`W62_ACTOR_KIND_TABLE`] entry then makes it compare `kind` against the
/// active id of each of the scene's four `0x23C`-stride records; a match means
/// the actor is already running and the call returns. Kind `1` additionally
/// checks a per-slot byte at `actor_base + slot + 0xB56`, and every kind checks
/// the actor-status byte at `actor_base + slot * 0x16 + kind + 0xAFE`.
///
/// The selected record is `scene + slot * 0x23C`. If its `+0x381` byte is
/// clear the function forwards to `0x801571A0` (start); otherwise it only
/// restarts the timer when `kind` equals the record's `+0x368` id, copying
/// `+0x370` into `+0x36C` and clearing `+0x37C`.
///
/// # Original
/// - Ghidra: `FUN_800b3600` at `0x800B3600` (268 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3600_FUN_800b3600.c`
/// - observed: the `r13-0x547c` early return, the four
///   `+0x381`/`+0x368` pairs at `0x368`, `0x5A4`, `0x7E0`, `0xA1C`, the
///   `+0xB56` and `+0xAFE` byte tests and the final `FUN_801571a0` call.
///
/// # Arguments
/// - `slot`: scene/actor slot, used for both the `0x23C` and `0x16` strides.
/// - `kind`: actor kind, used as the table index and the per-record id.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// May start an actor through `0x801571A0`, or rewrite `+0x224`/`+0x234` of
/// the matching bubble record.
///
/// # Safety
/// The scene pointer and the actor-status base must be readable; `slot` and
/// `kind` must stay inside the arrays the original indexes.
///
/// # Confidence
/// medium - every offset, stride and early return is literal; the record roles
/// (slot actor state versus shared status byte) are inferred from the strides.
pub unsafe fn d_game_com_show_fukidashi(slot: i32, kind: i32) {
    if read_u32(W62_SCENE_FREEZE) != 0 {
        return;
    }
    let scene = read_u32(W62_SCENE_OBJECT) as usize;
    // One speech bubble record per player.
    let slot_info = |i: usize| {
        let infos = DfukidashiManager::at(scene).infos_addr() as usize;
        DfukidashiInfo::at(infos + i * DfukidashiInfo::SIZE)
    };
    if read_u8(W62_ACTOR_KIND_TABLE + kind as usize) != 0 {
        // observed: four active-slot records, one per scene record.
        if slot_info(0).active() != 0 && kind == slot_info(0).kind() {
            return;
        }
        if slot_info(1).active() != 0 && kind == slot_info(1).kind() {
            return;
        }
        if slot_info(2).active() != 0 && kind == slot_info(2).kind() {
            return;
        }
        if slot_info(3).active() != 0 && kind == slot_info(3).kind() {
            return;
        }
    }
    let actor_base = read_u32(W62_ACTOR_TABLE) as usize;
    if kind == 1 && read_u8(actor_base + DInfo::OFFSET_UNK_B56 + slot as usize) != 0 {
        return;
    }
    if scene == 0 {
        return;
    }
    if read_u8(actor_base + DInfo::OFFSET_UNK_AFE + slot as usize * 0x16 + kind as usize) != 0 {
        return;
    }
    let record = slot_info(slot as usize);
    if record.active() == 0 {
        platform::call3(0x8015_71A0, scene as u32, slot as u32, kind as u32);
        return;
    }
    if kind != record.kind() {
        return;
    }
    record.set_unk_224(record.unk_228());
    record.set_unk_234(0);
}

// ---------------------------------------------------------------------------
// 0x800B3720
// ---------------------------------------------------------------------------

/// Forwards three arguments to `0x801571B0` when the scene object exists.
///
/// # Original
/// - Ghidra: `FUN_800b3720` at `0x800B3720` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3720_FUN_800b3720.c`
/// - observed: the `*(int *)(unaff_r13 + -0x5360) == 0` guard and the
///   `FUN_801571b0(*(int *)(unaff_r13 + -0x5360),param_1,param_2,param_3)` call.
///
/// # Arguments
/// - `a`, `b`, `c`: forwarded unchanged after the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x801571B0` performs on the scene object.
///
/// # Safety
/// The scene object must be live when it is non-null.
///
/// # Confidence
/// high - the null guard and the four-argument call are literal.
pub unsafe fn d_game_com_hide_fukidashi_for_level(a: u32, b: u32, c: u32) {
    let scene = read_u32(W62_SCENE_OBJECT);
    if scene == 0 {
        return;
    }
    platform::call4(0x8015_71B0, scene, a, b, c);
}

// ---------------------------------------------------------------------------
// 0x800B3780
// ---------------------------------------------------------------------------

/// Forwards two arguments to `0x80157310` when the scene object exists.
///
/// # Original
/// - Ghidra: `FUN_800b3780` at `0x800B3780` (32 bytes)
/// - Extent: `0x800B3780..0x800B37A0` (32 bytes), tail `b 0x80157310` at `0x800B379C`.
/// - Evidence: `work/ghidra/main-gb/export/800b3780_FUN_800b3780.c`
/// - observed: the same `r13-0x5360` guard, then
///   `FUN_80157310(*(int *)(unaff_r13 + -0x5360),param_1,param_2)`.
///
/// # Arguments
/// - `a`, `b`: forwarded unchanged after the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80157310` performs on the scene object.
///
/// # Safety
/// The scene object must be live when it is non-null.
///
/// # Confidence
/// high - the null guard and the three-argument call are literal.
pub unsafe fn d_game_com_hide_fukidashi_for_session(a: u32, b: u32) {
    let scene = read_u32(W62_SCENE_OBJECT);
    if scene == 0 {
        return;
    }
    platform::call3(0x8015_7310, scene, a, b);
}

// ---------------------------------------------------------------------------
// 0x800B37B0
// ---------------------------------------------------------------------------

/// Forwards two arguments to `0x80157360` when the scene object exists.
///
/// # Original
/// - Ghidra: `FUN_800b37b0` at `0x800B37B0` (32 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b37b0_FUN_800b37b0.c`
/// - observed: the same `r13-0x5360` guard, then
///   `FUN_80157360(*(int *)(unaff_r13 + -0x5360),param_1,param_2)`.
///
/// # Arguments
/// - `a`, `b`: forwarded unchanged after the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80157360` performs on the scene object.
///
/// # Safety
/// The scene object must be live when it is non-null.
///
/// # Confidence
/// high - the null guard and the three-argument call are literal.
pub unsafe fn d_game_com_fun_800b37b0(a: u32, b: u32) {
    let scene = read_u32(W62_SCENE_OBJECT);
    if scene == 0 {
        return;
    }
    platform::call3(0x8015_7360, scene, a, b);
}

// ---------------------------------------------------------------------------
// 0x800B3A30
// ---------------------------------------------------------------------------

/// Recomputes the packed status word published by the course manager.
///
/// Bit 0 is the AND of the two ready flags, bit 1 comes from
/// [`warning_manager_is_warning`], bit 2 is set when either the optional ready object accepts
/// `0x800D14E0` or the ready owner's `+0xB8` byte is non-zero, and bit 3 is set
/// when the current state object's `+0x1D0` word equals `2` (state kind from
/// `0x80109340`). The word is stored when it changed; when it becomes zero the
/// old value is only cleared if `0x8006A9A0` reports that the transition
/// finished. `0x8006A830` is always called with the old word first.
///
/// # Original
/// - Ghidra: `FUN_800b3a30` at `0x800B3A30` (240 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3a30_FUN_800b3a30.c`
/// - observed: the `-0x569f`/`-0x56a0` byte AND, the `-0x56a8` and `-0x5490`
///   tests, `iVar1 = FUN_80109340(); if (*(int *)(iVar1 + 0x1d0) == 2)`, and
///   the three-way store at `r13-0x5738`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing (the previous word is still readable at [`W62_STATUS_WORD`]).
///
/// # Side effects
/// Calls three or four helpers and rewrites the status word.
///
/// # Safety
/// The optional objects and the state object must be valid when non-null.
///
/// # Confidence
/// medium - every branch and mask is literal; the two argless callees only
/// return pointers here, and the state-kind field role is inferred.
pub unsafe fn d_game_com_set_game_stop() {
    let old = read_u32(W62_STATUS_WORD);
    platform::call1(0x8006_A830, old);
    let mut flags = 0u32;
    if read_u8(W62_READY_FLAG_A) != 0 && read_u8(W62_READY_FLAG_B) != 0 {
        flags |= 1;
    }
    if warning_manager_is_warning() != 0 {
        flags |= 2;
    }
    if read_u32(W62_READY_OBJECT) != 0 && platform::call1(0x800D_14E0, 0) != 0 {
        flags |= 4;
    }
    if read_u32(W62_READY_OWNER) != 0 {
        let owner = read_u32(W62_READY_OWNER) as usize;
        let owner_view = GameStopOwner::at(owner);
        if owner_view.unk_b8() != 0 {
            flags |= 4;
        }
    }
    let state = platform::call1(0x8010_9340, 0) as usize;
    if DHbmManage::at(state).state() == 2 {
        flags |= 8;
    }
    // observed: the export re-reads the word after 0x8006A830, which may
    // rewrite it, before deciding whether to publish the new bits.
    let current = read_u32(W62_STATUS_WORD);
    if current == 0 {
        write_u32(W62_STATUS_WORD, flags);
    } else if flags == 0 {
        if platform::call1(0x8006_A9A0, 0) != 0 {
            write_u32(W62_STATUS_WORD, 0);
        }
    } else {
        write_u32(W62_STATUS_WORD, flags);
    }
}

// ---------------------------------------------------------------------------
// 0x800B3B60
// ---------------------------------------------------------------------------

/// Builds a `0x10`-byte transform from two objects and applies it to a third.
///
/// The two source words are read at `first`/`second`; `alternate` selects the
/// transform builder `0x800CDC70` (zero) or `0x800CDDB0` (non-zero). The result
/// buffer is then handed to `0x800C9DF0` with `target` as its object.
///
/// # Original
/// - Ghidra: `FUN_800b3b60` at `0x800B3B60` (124 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3b60_FUN_800b3b60.c`
/// - observed: `FUN_800cdc70(*param_1,auStack_28,0x10,*param_2,0)` in the
///   `param_4 == 0` arm, the `FUN_800cddb0` twin, and
///   `FUN_800c9df0(param_3,auStack_28,0)`.
///
/// # Arguments
/// - `first`, `second`: objects whose first word feeds the transform builder.
/// - `target`: object that receives the built transform.
/// - `alternate`: selects the second builder.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Fills a `0x10`-byte stack transform and passes it to `0x800C9DF0`.
///
/// # Safety
/// `first`/`second` must point at readable words and `target` must accept the
/// transform; the two builders must honour the five-argument call.
///
/// # Confidence
/// medium - the call order, the `0x10` size and the flag are literal; the
/// transform layout is not visible in the export.
pub unsafe fn d_game_com_layout_disp_number(first: usize, second: usize, target: usize, alternate: i32) {
    let mut transform = crate::platform::GuestLocal::new( [0u8;
 0x24]);
    let first_word = read_u32(first);
    let second_word = read_u32(second);
    if alternate == 0 {
        platform::call5(
            0x800C_DC70,
            first_word,
            transform.as_mut_ptr() as u32,
            0x10,
            second_word,
            0,
        );
    } else {
        platform::call5(
            0x800C_DDB0,
            first_word,
            transform.as_mut_ptr() as u32,
            0x10,
            second_word,
            0,
        );
    }
    platform::call3(
        0x800C_9DF0,
        target as u32,
        transform.as_mut_ptr() as u32,
        0,
    );
}

// ---------------------------------------------------------------------------
// 0x800B3E50
// ---------------------------------------------------------------------------

/// Light for player models: chooses the light map textures of a model, using
/// command kind `3`.
///
/// The function takes the "current object" pair in `r3`/`r4` (`owner`/`token`),
/// registers two descriptor addresses
/// (`r13-0x7BC8` and `r13-0x7BC0`) through `0x80164C50`, then walks the list
/// returned by `0x80168400` / `0x8023B8C0`. Every element is first filtered by
/// the `+8` virtual test against the `0x802F8FF0` type record; accepted
/// elements are placed into a `0x4C`-byte iterator by `0x8025C660` and, when
/// `0x8025C510` yields a non-zero id, submitted to `0x8023D120` with kind `3`.
///
/// # Original
/// - Ghidra: `FUN_800b3e50` at `0x800B3E50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3e50_FUN_800b3e50.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B3E60`/`0x800B3F38`; the pair is the incoming `r3`/`r4`.
/// - observed: the two
///   `FUN_80164c50(r13 + -0x7bc8/-0x7bc0,...)` registrations, the
///   `(**(code **)(*piVar6 + 8))` test, and `FUN_8023d120(&local_54,3)`.
///
/// # Arguments
/// - `param_1`: owner/current object (`r3`).
/// - `param_2`: token stored next to the descriptors (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Registers two effect descriptors, walks the current list, and forwards up to
/// `0x8023B8C0` ids to the removal/submit helper.
///
/// # Safety
/// `param_1` must be live, its vtable entry `+8` must be callable, and
/// the iterator scratch block must stay writable for the callees.
///
/// # Confidence
/// medium - the strides, call order and kind are literal; the vtable test is
/// inferred from the decompiled shape.
pub unsafe fn d_game_com_set_soft_light_player(param_1: u32, param_2: u32) {
    let owner = param_1;
    let token = param_2;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x58]);
    let base = block.as_mut_ptr() as usize;
    let base_view = RecDGameComSetSoftLightPlayer::at(base);
    // observed: local_50 = FUN_80168400(owner) (`r3` is still the model at
    // 0x800B3E6C); the bound is re-read each pass.
    base_view.set_unk_8(platform::call1(0x8016_8400, owner));
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BC8) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BC0) as u32, owner, token);
    let mut index = 0u32;
    loop {
        let limit = platform::call1(0x8023_B8C0, (base + 8) as u32);
        if index >= limit {
            break;
        }
        let mut object = Bmdl::at(owner as usize).scn_obj();
        let mut matched = false;
        if object != 0 {
            base_view.set_unk_0(W62_EFFECT_TYPE as u32);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + crate::game::vslot::NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM) as usize, fn(u32, u32) -> u32);
            matched = method(object, base as u32) != 0;
        }
        let object = if matched { object } else { 0 };
        platform::call3(0x8025_C660, (base + 0xC) as u32, object, index);
        let entry = platform::call2(0x8025_C510, (base + 0xC) as u32, 0);
        if entry != 0 {
            base_view.set_unk_4(entry);
            platform::call2(0x8023_D120, (base + 4) as u32, 3);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B3F50
// ---------------------------------------------------------------------------

/// Light for the world map: chooses the light map textures of a model, using
/// command kind `1`.
///
/// This is the [`d_game_com_set_soft_light_player`] twin with only two descriptors
/// (`r13-0x7BB8` / `r13-0x7BB0`) and kind `1` in the final call.
///
/// # Original
/// - Ghidra: `FUN_800b3f50` at `0x800B3F50` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3f50_FUN_800b3f50.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B3F60`/`0x800B4038`; the pair is the incoming `r3`/`r4`.
/// - observed: the two `FUN_80164c50(r13 + -0x7bb8/-0x7bb0,...)` calls and
///   `FUN_8023d120(&local_54,1)`.
///
/// # Arguments
/// - `param_1`: owner/current object (`r3`).
/// - `param_2`: token stored next to the descriptors (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_game_com_set_soft_light_player`], with kind `1`.
///
/// # Safety
/// Same as [`d_game_com_set_soft_light_player`].
///
/// # Confidence
/// medium - identical literal structure to the kind-3 sibling; only the two
/// descriptor addresses and the kind differ.
pub unsafe fn d_game_com_set_soft_light_map(param_1: u32, param_2: u32) {
    let owner = param_1;
    let token = param_2;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x58]);
    let base = block.as_mut_ptr() as usize;
    let base_view = RecDGameComSetSoftLightMap::at(base);
    base_view.set_unk_8(platform::call1(0x8016_8400, owner)); // getResMdl(bmdl in r3)
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BB8) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BB0) as u32, owner, token);
    let mut index = 0u32;
    loop {
        let limit = platform::call1(0x8023_B8C0, (base + 8) as u32);
        if index >= limit {
            break;
        }
        let mut object = Bmdl::at(owner as usize).scn_obj();
        let mut matched = false;
        if object != 0 {
            base_view.set_unk_0(W62_EFFECT_TYPE as u32);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + crate::game::vslot::NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM) as usize, fn(u32, u32) -> u32);
            matched = method(object, base as u32) != 0;
        }
        let object = if matched { object } else { 0 };
        platform::call3(0x8025_C660, (base + 0xC) as u32, object, index);
        let entry = platform::call2(0x8025_C510, (base + 0xC) as u32, 0);
        if entry != 0 {
            base_view.set_unk_4(entry);
            platform::call2(0x8023_D120, (base + 4) as u32, 1);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B4050
// ---------------------------------------------------------------------------

/// Light for bosses: chooses the light map textures of a model, using command kind
/// `5`.
///
/// Four descriptors (`r13-0x7BA8..0x7B90`) are registered before the walk;
/// the traversal and the kind-`5` submission are identical to
/// [`d_game_com_set_soft_light_player`].
///
/// # Original
/// - Ghidra: `FUN_800b4050` at `0x800B4050` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4050_FUN_800b4050.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B4060`/`0x800B4158`; the pair is the incoming `r3`/`r4`.
/// - observed: the four `FUN_80164c50(r13 + -0x7ba8..-0x7b90,...)` calls and
///   `FUN_8023d120(&local_54,5)`.
///
/// # Arguments
/// - `param_1`: owner/current object (`r3`).
/// - `param_2`: token stored next to the descriptors (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_game_com_set_soft_light_player`], with four descriptors and kind `5`.
///
/// # Safety
/// Same as [`d_game_com_set_soft_light_player`].
///
/// # Confidence
/// medium - literal sibling of the kind-3 pass.
pub unsafe fn d_game_com_set_soft_light_boss(param_1: u32, param_2: u32) {
    let owner = param_1;
    let token = param_2;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x58]);
    let base = block.as_mut_ptr() as usize;
    let base_view = RecDGameComSetSoftLightBoss::at(base);
    base_view.set_unk_8(platform::call1(0x8016_8400, owner)); // getResMdl(bmdl in r3)
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BA8) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7BA0) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B98) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B90) as u32, owner, token);
    let mut index = 0u32;
    loop {
        let limit = platform::call1(0x8023_B8C0, (base + 8) as u32);
        if index >= limit {
            break;
        }
        let mut object = Bmdl::at(owner as usize).scn_obj();
        let mut matched = false;
        if object != 0 {
            base_view.set_unk_0(W62_EFFECT_TYPE as u32);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + crate::game::vslot::NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM) as usize, fn(u32, u32) -> u32);
            matched = method(object, base as u32) != 0;
        }
        let object = if matched { object } else { 0 };
        platform::call3(0x8025_C660, (base + 0xC) as u32, object, index);
        let entry = platform::call2(0x8025_C510, (base + 0xC) as u32, 0);
        if entry != 0 {
            base_view.set_unk_4(entry);
            platform::call2(0x8023_D120, (base + 4) as u32, 5);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B4170
// ---------------------------------------------------------------------------

/// Light for enemies: chooses the light map textures of a model, using command
/// kind `4`.
///
/// Six descriptors (`r13-0x7B88..0x7B60`) are registered before the walk;
/// the traversal and the kind-`4` submission are identical to
/// [`d_game_com_set_soft_light_player`].
///
/// # Original
/// - Ghidra: `FUN_800b4170` at `0x800B4170` (316 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4170_FUN_800b4170.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B4180`/`0x800B4298`; the pair is the incoming `r3`/`r4`.
/// - observed: the six `FUN_80164c50(r13 + -0x7b88..-0x7b60,...)` calls and
///   `FUN_8023d120(&local_54,4)`.
///
/// # Arguments
/// - `param_1`: owner/current object (`r3`).
/// - `param_2`: token stored next to the descriptors (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_game_com_set_soft_light_player`], with six descriptors and kind `4`.
///
/// # Safety
/// Same as [`d_game_com_set_soft_light_player`].
///
/// # Confidence
/// medium - literal sibling of the kind-3 pass.
pub unsafe fn d_game_com_set_soft_light_enemy(param_1: u32, param_2: u32) {
    let owner = param_1;
    let token = param_2;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x58]);
    let base = block.as_mut_ptr() as usize;
    let base_view = RecDGameComSetSoftLightEnemy::at(base);
    base_view.set_unk_8(platform::call1(0x8016_8400, owner)); // getResMdl(bmdl in r3)
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B88) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B80) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B78) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B70) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B68) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B60) as u32, owner, token);
    let mut index = 0u32;
    loop {
        let limit = platform::call1(0x8023_B8C0, (base + 8) as u32);
        if index >= limit {
            break;
        }
        let mut object = Bmdl::at(owner as usize).scn_obj();
        let mut matched = false;
        if object != 0 {
            base_view.set_unk_0(W62_EFFECT_TYPE as u32);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + crate::game::vslot::NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM) as usize, fn(u32, u32) -> u32);
            matched = method(object, base as u32) != 0;
        }
        let object = if matched { object } else { 0 };
        platform::call3(0x8025_C660, (base + 0xC) as u32, object, index);
        let entry = platform::call2(0x8025_C510, (base + 0xC) as u32, 0);
        if entry != 0 {
            base_view.set_unk_4(entry);
            platform::call2(0x8023_D120, (base + 4) as u32, 4);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B42B0
// ---------------------------------------------------------------------------

/// Light for map objects: chooses the light map textures of a model, using command
/// kind `2`.
///
/// Four descriptors (`r13-0x7B58..0x7B40`) are registered before the walk;
/// the traversal and the kind-`2` submission are identical to
/// [`d_game_com_set_soft_light_player`].
///
/// # Original
/// - Ghidra: `FUN_800b42b0` at `0x800B42B0` (284 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b42b0_FUN_800b42b0.c`
/// - Removed: the modelled `0x802DCD74`/`0x802DCDC0` calls. They are the
///   `_savegpr_27`/`_restgpr_27` compiler helpers (register spill/restore
///   only) at `0x800B42C0`/`0x800B43B8`; the pair is the incoming `r3`/`r4`.
/// - observed: the four `FUN_80164c50(r13 + -0x7b58..-0x7b40,...)` calls and
///   `FUN_8023d120(&local_54,2)`.
///
/// # Arguments
/// - `param_1`: owner/current object (`r3`).
/// - `param_2`: token stored next to the descriptors (`r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Same shape as [`d_game_com_set_soft_light_player`], with four descriptors and kind `2`.
///
/// # Safety
/// Same as [`d_game_com_set_soft_light_player`].
///
/// # Confidence
/// medium - literal sibling of the kind-3 pass.
pub unsafe fn d_game_com_set_soft_light_map_obj(param_1: u32, param_2: u32) {
    let owner = param_1;
    let token = param_2;
    let mut block = crate::platform::GuestLocal::new( [0u8;
 0x58]);
    let base = block.as_mut_ptr() as usize;
    let base_view = RecDGameComSetSoftLightMapObj::at(base);
    base_view.set_unk_8(platform::call1(0x8016_8400, owner)); // getResMdl(bmdl in r3)
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B58) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B50) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B48) as u32, owner, token);
    platform::call3(0x8016_4C50, (SDA_BASE - 0x7B40) as u32, owner, token);
    let mut index = 0u32;
    loop {
        let limit = platform::call1(0x8023_B8C0, (base + 8) as u32);
        if index >= limit {
            break;
        }
        let mut object = Bmdl::at(owner as usize).scn_obj();
        let mut matched = false;
        if object != 0 {
            base_view.set_unk_0(W62_EFFECT_TYPE as u32);
            let vtable = read_u32(object as usize) as usize;
            let method = crate::platform::guest_fn!(read_u32(vtable + crate::game::vslot::NW4R_G3D_G3D_OBJ_IS_DERIVED_FROM) as usize, fn(u32, u32) -> u32);
            matched = method(object, base as u32) != 0;
        }
        let object = if matched { object } else { 0 };
        platform::call3(0x8025_C660, (base + 0xC) as u32, object, index);
        let entry = platform::call2(0x8025_C510, (base + 0xC) as u32, 0);
        if entry != 0 {
            base_view.set_unk_4(entry);
            platform::call2(0x8023_D120, (base + 4) as u32, 2);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B44D0
// ---------------------------------------------------------------------------

/// Forwards an argument triple to the two text-object entry points.
///
/// # Original
/// - Ghidra: `FUN_800b44d0` at `0x800B44D0` (100 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b44d0_FUN_800b44d0.c`
/// - observed: `uVar1 = *(undefined4 *)(unaff_r13 + -0x53b8);`, then
///   `FUN_8010c7f0(uVar1,param_1,param_2,param_3)` and
///   `FUN_8010c9a0(uVar1,param_1,param_2)`.
///
/// # Arguments
/// - `a`, `b`, `c`: forwarded unchanged after the shared object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two calls into the text object at [`W62_TEXT_OBJECT_B`].
///
/// # Safety
/// That object must be live.
///
/// # Confidence
/// high - the shared object and both arg lists are literal.
pub unsafe fn d_game_com_select_cursor_setup(a: u32, b: u32, c: u32) {
    let object = read_u32(W62_TEXT_OBJECT_B);
    platform::call4(0x8010_C7F0, object, a, b, c);
    platform::call3(0x8010_C9A0, object, a, b);
}

// ---------------------------------------------------------------------------
// 0x800B4540
// ---------------------------------------------------------------------------

/// Cancels the pending event `0x2B9` if it reached its armed state.
///
/// The event object is looked up with `0x8006C500(0x2B9,0)`. When it exists and
/// both `+0x279` and `+0x27A` bytes are non-zero, `0x801F38F0` is called and
/// `+0x27A` is cleared.
///
/// # Original
/// - Ghidra: `FUN_800b4540` at `0x800B4540` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4540_FUN_800b4540.c`
/// - observed: `iVar1 = FUN_8006c500(0x2b9,0);` followed by the two byte tests
///   and `thunk_FUN_801f38f0(); *(undefined1 *)(iVar1 + 0x27a) = 0;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x801F38F0` and clears the armed byte.
///
/// # Safety
/// The event object must be live when the lookup succeeds.
///
/// # Confidence
/// high - the event id, guards and store are literal; the event role is
/// inferred from the neighbouring lookup helper.
pub unsafe fn d_game_com_easy_pairing_stop() {
    let event = platform::call2(0x8006_C500, 0x2B9, 0);
    if event == 0 {
        return;
    }
    let actor = DProfile2b9::at(event as usize);
    if actor.unk_279() == 0 || actor.armed() == 0 {
        return;
    }
    platform::call0(0x801F_38F0);
    actor.set_armed(0);
}

// ---------------------------------------------------------------------------
// 0x800B45A0
// ---------------------------------------------------------------------------

/// Arms the completion flag of event `0x2B9`.
///
/// Same lookup and guard as [`d_game_com_easy_pairing_stop`], but instead of cancelling it sets
/// byte `+0x27B` to `1`.
///
/// # Original
/// - Ghidra: `FUN_800b45a0` at `0x800B45A0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b45a0_FUN_800b45a0.c`
/// - observed: `FUN_8006c500(0x2b9,0)`, the `+0x279`/`+0x27A` tests and
///   `*(undefined1 *)(iVar1 + 0x27b) = 1;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Sets byte `+0x27B` of the event object.
///
/// # Safety
/// The event object must be live when the lookup succeeds.
///
/// # Confidence
/// high - the event id, guards and store are literal.
pub unsafe fn d_game_com_easy_pairing_resume() {
    let event = platform::call2(0x8006_C500, 0x2B9, 0);
    if event == 0 {
        return;
    }
    let actor = DProfile2b9::at(event as usize);
    if actor.unk_279() == 0 || actor.armed() == 0 {
        return;
    }
    actor.set_completed(1);
}

// ---------------------------------------------------------------------------
// 0x800B4600
// ---------------------------------------------------------------------------

/// Tail-branch thunk for [`d_game_com_get_language_hbm`] (the mode classifier).
///
/// The four-byte body is a single unconditional branch to `0x800B4610`;
/// expressing it as a call to the translated function keeps the same
/// observable behaviour, because the target returns straight to this thunk's
/// caller and neither side touches a stack frame.
///
/// # Original
/// - Ghidra: `thunk_FUN_800b4610` at `0x800B4600` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4600_thunk_FUN_800b4610.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x800B4600` in
///   `work/dol/main.elf` is `0x48000010`, i.e. `b 0x800B4610` (opcode 18,
///   `LI = +0x10`). The export prints the target's body, which is the
///   `FUN_801dd320` mode check already translated as [`d_game_com_get_language_hbm`].
///
/// # Arguments
/// None. The branch forwards the caller's registers unchanged, but the target
/// ignores all of them.
///
/// # Returns
/// The target's `r3`: `3` or `4` from the low byte of `0x801DD320`, else `1`.
///
/// # Side effects
/// Those of [`d_game_com_get_language_hbm`] - the `0x801DD320` query only, no stores.
///
/// # Safety
/// `0x801DD320` must be callable without arguments, exactly as for
/// [`d_game_com_get_language_hbm`].
///
/// # Confidence
/// high - the 4-byte `b 0x800B4610` is verified in the ELF and the export is
/// the target body verbatim.
pub unsafe fn d_game_com_get_language6() -> u32 {
    d_game_com_get_language_hbm()
}

// ---------------------------------------------------------------------------
// 0x800B4610
// ---------------------------------------------------------------------------

/// Returns the current game mode, collapsing everything except `3` and `4`.
///
/// # Original
/// - Ghidra: `FUN_800b4610` at `0x800B4610` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4610_FUN_800b4610.c`
/// - observed: `uVar1 = FUN_801dd320(); if (((uVar1 & 0xff) != 3) &&
///   ((uVar1 & 0xff) != 4)) { uVar1 = 1; } return uVar1;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// `1` for every mode other than `3` and `4`, otherwise the low byte of
/// `0x801DD320`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `0x801DD320` must be callable without arguments.
///
/// # Confidence
/// high - the mask, the two comparisons and the fallback are literal.
pub unsafe fn d_game_com_get_language_hbm() -> u32 {
    let mode = platform::call1(0x801D_D320, 0) & 0xFF;
    if mode != 3 && mode != 4 {
        1
    } else {
        mode
    }
}

// ---------------------------------------------------------------------------
// 0x800B4650
// ---------------------------------------------------------------------------

/// Builds a 100-byte event name from a fixed prefix, the mode suffix and a
/// caller text.
///
/// The buffer is zeroed with `0x800046B4`, then `0x802E1A68` appends the
/// prefix at `r13-0x7B28`, the mode-specific fragment (`r13-0x7B18` for mode
/// `3`, `r13-0x7B10` for mode `4`, `r13-0x7B20` otherwise) and finally the
/// caller's `text`. Both string calls use the bound `99`.
///
/// # Original
/// - Ghidra: `FUN_800b4650` at `0x800B4650` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4650_FUN_800b4650.c`
/// - observed: `FUN_800046b4(param_2,0,100);`, three `FUN_802e1a68(param_2, r13 -
///   0x7bXX, 99)` variants selected by `thunk_FUN_800b4610()`, and the final
///   `FUN_802e1a68(param_2,param_1,99);`.
///
/// # Arguments
/// - `text`: last string appended (the caller's identifier).
/// - `buffer`: 100-byte destination.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes the composed name into `buffer`.
///
/// # Safety
/// `buffer` must be writable for 100 bytes, and `text` must be a valid
/// NUL-terminated string.
///
/// # Confidence
/// medium - the memset/append order and the three fragment addresses are
/// literal; `0x802E1A68` is taken as `strncat` from the wave-59 path builders
/// and `0x800046B4` as the memset wrapper.
pub unsafe fn d_game_com_area_language_folder(text: u32, buffer: u32) {
    platform::call3(MEMSET_WRAPPER, buffer, 0, 100);
    platform::call3(W59_STRNCAT, buffer, (SDA_BASE - 0x7B28) as u32, 99);
    let mode = d_game_com_get_language_hbm() as u8;
    if mode == 3 {
        platform::call3(W59_STRNCAT, buffer, (SDA_BASE - 0x7B18) as u32, 99);
    } else if mode == 4 {
        platform::call3(W59_STRNCAT, buffer, (SDA_BASE - 0x7B10) as u32, 99);
    } else {
        platform::call3(W59_STRNCAT, buffer, (SDA_BASE - 0x7B20) as u32, 99);
    }
    platform::call3(W59_STRNCAT, buffer, text, 99);
}

// ---------------------------------------------------------------------------
// 0x800B3750
// ---------------------------------------------------------------------------

/// Forwards three words to the scene object when one is installed.
///
/// The scene/camera owner behind `r13-0x5360` (the same object wave 62 read)
/// is optional; when it is null the call is skipped entirely.
///
/// # Original
/// - Ghidra: `FUN_800b3750` at `0x800B3750` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3750_FUN_800b3750.c`
/// - observed: `if (*(int *)(unaff_r13 + -0x5360) == 0) return;` and
///   `FUN_80157220(*(int *)(unaff_r13 + -0x5360),param_1,param_2,param_3)`.
///
/// # Arguments
/// - `a`, `b`, `c`: forwarded unchanged after the scene object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Whatever `0x80157220` performs on the scene.
///
/// # Safety
/// The scene object must be live when non-null.
///
/// # Confidence
/// high - the null guard and the four-argument call are literal.
pub unsafe fn d_game_com_hide_fukidashi_temporarily(a: u32, b: u32, c: u32) {
    let scene = read_u32(W62_SCENE_OBJECT);
    if scene == 0 {
        return;
    }
    platform::call4(0x8015_7220, scene, a, b, c);
}

// ---------------------------------------------------------------------------
// 0x800B3A20
// ---------------------------------------------------------------------------

/// Clears the packed course-manager status word.
///
/// The word is the one [`d_game_com_set_game_stop`] recomputes at `r13-0x5738`; this entry
/// is the unconditional reset used when a course is torn down.
///
/// # Original
/// - Ghidra: `FUN_800b3a20` at `0x800B3A20` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3a20_FUN_800b3a20.c`
/// - observed: `*(undefined4 *)(unaff_r13 + -0x5738) = 0;`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes zero to [`W62_STATUS_WORD`].
///
/// # Safety
/// The small-data word must be writable.
///
/// # Confidence
/// high - one literal word store.
pub unsafe fn d_game_com_clear_game_stop() {
    write_u32(W62_STATUS_WORD, 0);
}

// ---------------------------------------------------------------------------
// 0x800B3B50
// ---------------------------------------------------------------------------

/// Returns the packed status word filtered by `mask`.
///
/// # Original
/// - Ghidra: `FUN_800b3b50` at `0x800B3B50` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3b50_FUN_800b3b50.c`
/// - observed: `return *(uint *)(unaff_r13 + -0x5738) & param_1;`.
///
/// # Arguments
/// - `mask`: bits the caller is interested in.
///
/// # Returns
/// The status word ANDed with `mask`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The small-data word must be readable.
///
/// # Confidence
/// high - one load and one mask.
pub unsafe fn d_game_com_is_game_stop(mask: u32) -> u32 {
    read_u32(W62_STATUS_WORD) & mask
}

// ---------------------------------------------------------------------------
// 0x800B3C50
// ---------------------------------------------------------------------------

/// Publishes one entry of the two lazy colour tables into a renderer record.
///
/// Both tables are four 4-byte entries in BSS, filled from literals on first
/// use and guarded by two separate bytes. The record is obtained from vtable
/// slot `+0x78` of `this` and receives eight `u16` values: the four bytes of
/// table A at `+0x10..+0x17` and the four bytes of table B at `+0x18..+0x1F`.
///
/// # Original
/// - Ghidra: `FUN_800b3c50` at `0x800B3C50` (508 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3c50_FUN_800b3c50.c`
/// - observed: the two `-0x5734`/`-0x5733` guards, the 16 literal byte stores
///   into `0x80358A58` and `0x80358A68`, `iVar7 = (**(code **)(*param_1 +
///   0x78))(param_1,0)`, `param_2 = param_2 * 4`, and the eight
///   `*(ushort *)(iVar7 + 0x10..0x1E)` stores.
///
/// # Arguments
/// - `this`: object whose vtable slot `+0x78` yields the target record.
/// - `index`: colour slot, multiplied by four; the tables only hold four
///   entries, so `0..3` is the valid range (observed from the table size).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Initialises the two BSS tables on first call and writes eight bytes into
/// the returned record.
///
/// # Safety
/// `this` must expose a live vtable with a callable `+0x78` slot and `index`
/// must select an existing entry.
///
/// # Confidence
/// high - every literal, guard and store is spelled out in the export.
pub unsafe fn d_game_com_window_pane_color_set(this: usize, index: u32) {
    if read_u8(W75_COLOR_A_READY) == 0 {
        let mut offset = 0;
        while offset < 16 {
            DatW75ColorTableA::at(W75_COLOR_TABLE_A).set_unk_0_by_1(
                offset,
                [
                    0x32, 0, 0, 0, 0, 0x46, 0x14, 0, 0, 0, 0x5a, 0, 0x28, 0x28, 0, 0,
                ][offset],
            );
            offset += 1;
        }
        write_u8(W75_COLOR_A_READY, 1);
    }
    if read_u8(W75_COLOR_B_READY) == 0 {
        let mut offset = 0;
        while offset < 16 {
            DatW75ColorTableB::at(W75_COLOR_TABLE_B)
                .set_unk_0_by_1(offset, W75_COLOR_ENTRIES_B[offset]);
            offset += 1;
        }
        write_u8(W75_COLOR_B_READY, 1);
    }
    let vtable = read_u32(this) as usize;
    let getter = read_u32(vtable + crate::game::vslot::NW4R_LYT_WINDOW_GET_FRAME_MATERIAL) as usize;
    let record = platform::call2(getter, this as u32, 0) as usize;
    let base = index.wrapping_mul(4) as usize;
    let material = LytMaterial::at(record);
    let color_0 = material.tev_color_0_addr() as usize;
    let color_0_view = GxColorS10::at(color_0);
    let color_1 = material.tev_color_1_addr() as usize;
    let color_1_view = GxColorS10::at(color_1);
    color_0_view.set_r(DatW75ColorTableA::at(W75_COLOR_TABLE_A).unk_0_by_1(base) as u16);
    color_0_view.set_g(DatW75ColorTableA::at(W75_COLOR_TABLE_A).unk_1_by_1(base) as u16);
    color_0_view.set_b(DatW75ColorTableA::at(W75_COLOR_TABLE_A).unk_2_by_1(base) as u16);
    color_0_view.set_a(DatW75ColorTableA::at(W75_COLOR_TABLE_A).unk_3_by_1(base) as u16);
    color_1_view.set_r(DatW75ColorTableB::at(W75_COLOR_TABLE_B).unk_0_by_1(base) as u16);
    color_1_view.set_g(DatW75ColorTableB::at(W75_COLOR_TABLE_B).unk_1_by_1(base) as u16);
    color_1_view.set_b(DatW75ColorTableB::at(W75_COLOR_TABLE_B).unk_2_by_1(base) as u16);
    color_1_view.set_a(DatW75ColorTableB::at(W75_COLOR_TABLE_B).unk_3_by_1(base) as u16);
}

// ---------------------------------------------------------------------------
// 0x800B4DE0
// ---------------------------------------------------------------------------

/// Raises the "select" prompt when the course is idle and the area id is `5`.
///
/// The prompt is skipped while the busy word is non-zero, while the prompt-kind
/// byte is already `0x28` (`(`), or while the area id is not `5`. Bit `0x10` of
/// the course-mode word suppresses the record lookup and reports success
/// directly.
///
/// # Original
/// - Ghidra: `FUN_800b4de0` at `0x800B4DE0` (148 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4de0_FUN_800b4de0.c`
/// - observed: `if (((*(int *)(unaff_r13 + -0x5460) == 0) &&
///   (DAT_80315b9d != '(')) && (*(short *)(unaff_r13 + -0x6f4e) == 5))`, the
///   `& 0x10` test on `r13-0x5700`, then
///   `FUN_800e0380(*(r13-0x5640), 0xffffffff)` and
///   `FUN_800ce3c0(record, DAT_80315b9c, DAT_80315b9d, 0x30)`.
///
/// # Arguments
/// None; every input is a global.
///
/// # Returns
/// `1` when the prompt is skipped or the emit reports success, otherwise the
/// emit result.
///
/// # Side effects
/// May create one message record and emit one message of kind `0x30`.
///
/// # Safety
/// Must run on the game thread with the course manager live.
///
/// # Confidence
/// high - both guards, the four literals and both calls are literal.
pub unsafe fn d_game_com_is_now_course_clear() -> u32 {
    if read_i32(W88_G_SELECT_BUSY) == 0
        && read_u8(W88_DAT_80315B9D) != 0x28
        && read_u16(W88_G_AREA_ID) as i16 == 5
    {
        if read_u32(G_COURSE_MODE) & 0x10 != 0 {
            return 1;
        }
        let record = platform::call2(W88_SLOT_OPEN, read_u32(G_WORLD_STATE), 0xffff_ffff);
        return platform::call4(
            W88_SLOT_EMIT,
            record,
            read_u8(W88_DAT_80315B9C) as u32,
            read_u8(W88_DAT_80315B9D) as u32,
            0x30,
        );
    }
    1
}

// ---------------------------------------------------------------------------
// 0x800B4E80
// ---------------------------------------------------------------------------

/// Emits one prompt/message of kind `0..8`, or clears the eight slot flags.
///
/// Kind `8` is the "clear all" case: it walks the eight flag words and stops at
/// the first one that cannot be emitted, returning `0`. Every other kind hands
/// the table word at `0x802F0B0C + kind*4` to `0x800FAE40`.
///
/// # Original
/// - Ghidra: `FUN_800b4e80` at `0x800B4E80` (180 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4e80_FUN_800b4e80.c`
/// - observed: `if (param_1 < 9)`, the `param_1 == 8` eight-iteration
///   `FUN_800ce3c0(uVar1, 8, iVar3, 0x30)` loop, and
///   `FUN_800fae40(param_1, *(undefined4 *)(&DAT_802f0b0c + param_1 * 4))`.
///
/// # Arguments
/// - `kind`: prompt/message kind; only `0..8` is handled.
/// - `arg`: second argument of the record lookup (usually `-1`).
///
/// # Returns
/// The emit/lookup result, `1` after a full kind-8 sweep, or `0`.
///
/// # Side effects
/// May create one record plus up to eight message entries.
///
/// # Safety
/// The course manager must be live.
///
/// # Confidence
/// high - the bound, both arms and the table stride are literal.
pub unsafe fn d_game_com_is_world_clear(kind: u32, arg: i32) -> u32 {
    if kind < 9 {
        let record = platform::call2(W88_SLOT_OPEN, read_u32(G_WORLD_STATE), arg as u32);
        if kind == 8 {
            let mut index = 0u32;
            while index < 8 {
                if platform::call4(W88_SLOT_EMIT, record, 8, index, 0x30) == 0 {
                    return 0;
                }
                index += 1;
            }
            return 1;
        }
        return platform::call2(
            W88_FLAG_GET,
            kind,
            DatW88Tbl802f0b0c::at(W88_TBL_802F0B0C).unk_0_by_4(kind as usize),
        );
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800B50F0
// ---------------------------------------------------------------------------

/// Copies one of two `r2` words into both halves of a two-word output.
///
/// The selection is the sound-bank inquiry `0x801DD1D0`: a result of exactly
/// `1` takes the `r2-0x6AE8` word, anything else the `r2-0x6AE4` word. Both
/// words go to `+0` and `+4` of the output, so the caller always gets a pair of
/// identical values.
///
/// # Original
/// - Ghidra: `FUN_800b50f0` at `0x800B50F0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b50f0_FUN_800b50f0.c`
/// - observed: `cVar2 = thunk_FUN_801dd1d0();`, `if (cVar2 == '\x01')`, the
///   two `*(float *)(unaff_r2 + -0x6ae8)`/`-0x6ae4` loads and the four stores.
///
/// # Arguments
/// - `out`: two writable words.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Two word stores; may query the sound bank.
///
/// # Safety
/// `out` must be writable for eight bytes.
///
/// # Confidence
/// medium - the guard and stores are literal; the two `r2` words are unnamed.
pub unsafe fn d_game_com_disp_size_scale(out: usize) {
    let word = if call0_ret(W88_BANK_READY) as u8 == 1 {
        read_u32(W88_R2_6AE8)
    } else {
        read_u32(W88_R2_6AE4)
    };
    write_u32(out, word);
    write_u32(out + 4, word);
}

// ---------------------------------------------------------------------------
// 0x800B5400
// ---------------------------------------------------------------------------

/// Re-seeds the eight per-kind flag words from the eight prompt kinds.
///
/// Two sweeps run over the eight kinds: the first stops at the first flag that
/// cannot be read, and when all eight read back the "all" entry `8` is written.
/// The second sweep writes every kind whose [`d_game_com_is_world_clear`] reports non-zero.
///
/// # Original
/// - Ghidra: `FUN_800b5400` at `0x800B5400` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b5400_FUN_800b5400.c`
/// - observed: `iVar4 = *(int *)(unaff_r13 + -0x5640) + 0x20;`, the two
///   `while (iVar3 < 8)` loops, `FUN_800fae40(8, iVar3)` and
///   `FUN_800ce680(iVar4, 8)` / `FUN_800ce680(iVar4, iVar3)`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to nine flag words of the record at `[r13-0x5640]+0x20`.
///
/// # Safety
/// `*(r13-0x5640)` must be a live record with `0x20` readable bytes.
///
/// # Confidence
/// high - both loops, the base and the two calls are literal.
pub unsafe fn d_game_com_set_world_clear_flag() {
    let flags = DSaveMng::at(read_u32(G_WORLD_STATE) as usize).header().addr as usize;
    let mut all = true;
    let mut index = 0u32;
    while index < 8 {
        if platform::call2(W88_FLAG_GET, 8, index) == 0 {
            all = false;
            break;
        }
        index += 1;
    }
    if all {
        platform::call2(W88_FLAG_SET, flags as u32, 8);
    }
    let mut index = 0u32;
    while index < 8 {
        if crate::platform::in_frame(0x800B_4E80, || d_game_com_is_world_clear(index, -1)) != 0 {
            platform::call2(W88_FLAG_SET, flags as u32, index);
        }
        index += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B54B0
// ---------------------------------------------------------------------------

/// Tail-branch thunk for the settings item-1 byte reader `0x801DD1D0`.
///
/// The four-byte body is a single unconditional branch to `0x801DD1D0`
/// (`runtime::dvd::sc_get_aspect_ratio`); as with the other thunks in this tree the
/// call form below is the same observable behaviour. The rest of this file
/// reaches the same routine through `call0_ret(0x801D_D1D0)`, so the body uses
/// that existing helper.
///
/// # Original
/// - Ghidra: `thunk_FUN_801dd1d0` at `0x800B54B0` (4 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b54b0_thunk_FUN_801dd1d0.c`
/// - observed: `functions.tsv` gives 4 bytes, and the word at `0x800B54B0` in
///   `work/dol/main.elf` is `0x48127D20`, i.e. `b 0x801DD1D0` (opcode 18,
///   `LI = +0x127D20`). The export prints the target's body: the
///   `0x801DC8B0(buffer, 1)` read that returns `1` only when the byte is `1`.
///
/// # Arguments
/// None. The target ignores the caller's registers.
///
/// # Returns
/// `1` when the item-1 byte reads back as `1`, otherwise `0`.
///
/// # Side effects
/// The `0x801DC8B0` DVD settings read and its lock/unlock pair, as in
/// `runtime::dvd::sc_get_aspect_ratio`; no stores outside that routine.
///
/// # Safety
/// The DVD settings reader `0x801DC8B0` must be callable, which it is whenever
/// the other stage bodies that poll `0x801D_D1D0` run.
///
/// # Confidence
/// high - the 4-byte `b 0x801DD1D0` is verified in the ELF and the export is
/// the target body verbatim.
pub unsafe fn d_game_com_get_aspect_ratio() -> u8 {
    call0_ret(0x801D_D1D0) as u8
}

// ---------------------------------------------------------------------------
// 0x800B54C0
// ---------------------------------------------------------------------------

/// Fills `bytes[0..len]` with `0, 1, 2, ...` and then shuffles it in place.
///
/// The fill is printed as an eight-way unrolled block in the export; the plain
/// loop below writes the same bytes in the same order. The shuffle keeps the
/// export's exact shape: `len` rounds are run and each one swaps element `0`
/// with the byte at the index returned by `0x800B2EE0(len)`.
///
/// # Original
/// - Ghidra: `FUN_800b54c0` at `0x800B54C0` (292 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b54c0_FUN_800b54c0.c`
/// - observed: the unrolled `param_1[iVar3] = cVar6; ... param_1[iVar3 + 7] =
///   cVar6 + '\a';` block with `uVar7 = param_2 - 1U >> 3`, then the tail
///   `*puVar4 = (char)iVar5;` loop and the
///   `iVar3 = FUN_800b2ee0(param_2); ... *param_1 = param_1[iVar3];` swap loop.
///
/// # Arguments
/// - `bytes`: byte buffer of at least `len` bytes.
/// - `len`: element count; nothing is written for `len <= 0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `len` bytes and consumes one `0x800B2EE0` result per round.
///
/// # Safety
/// `bytes` must be writable for `len` bytes and the random index must stay
/// inside the buffer (the original does not bound-check it).
///
/// # Confidence
/// medium - the fill is exact, but `0x800B2EE0` is typed `void` by Ghidra and
/// its `r3` is used here as the swap index.
pub unsafe fn d_game_com_set_random_array(bytes: usize, len: i32) {
    if len > 0 {
        let count = len as usize;
        let mut index = 0usize;
        while index < count {
            RecDGameComSetRandomArrayBytes::at(bytes).set_unk_0_by_1(index, index as u8);
            index += 1;
        }
    }
    let rounds = if len > 0 { len as usize } else { 0 };
    let mut round = 0usize;
    while round < rounds {
        let other = platform::call1(W88_RAND_INDEX, len as u32) as usize;
        let first = read_u8(bytes);
        write_u8(bytes, RecDGameComSetRandomArrayBytes::at(bytes).unk_0_by_1(other));
        RecDGameComSetRandomArrayBytes::at(bytes).set_unk_0_by_1(other, first);
        round += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800B55F0
// ---------------------------------------------------------------------------

/// Tests whether a point sprite lies outside the visible x/z window.
///
/// The point is `+0x00/+0x04` of `point`, the sprite is `x, y, width, height` in
/// `rect`. The point is shifted by the scene's x wrap
/// ([`bg_scene_wrap_x`]) and by the scene's z origin `+0x3C`, then compared
/// against the scene limits at `+0x40`/`+0x44` with one texel of margin.
///
/// # Original
/// - Ghidra: `FUN_800b55f0` at `0x800B55F0` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b55f0_FUN_800b55f0.c`
/// - observed: `dVar9 = (double)FUN_80082240(*(undefined4 *)(unaff_r13 +
///   -0x5880));`, `fVar1 = (float)((double)((fVar1 + fVar2) - fVar3) - dVar9);`,
///   the `+0x3c`/`+0x40`/`+0x44` reads and the two `return 1` arms.
///
/// # Arguments
/// - `point`: two `f32` values (x, y).
/// - `rect`: four `f32` values (x, y, width, height).
///
/// # Returns
/// `1` when the sprite is off-screen, `0` when it is visible.
///
/// # Safety
/// Both pointers must be readable for the sizes above and the BG scene
/// ([`G_BG_SCENE`]) must be live.
///
/// # Confidence
/// medium - the arithmetic and both reject arms are literal; the export drops
/// the float argument of `0x80082240`, so the sum is passed there by inference.
pub unsafe fn d_game_com_some_check(point: usize, rect: usize) -> u32 {
    let rect_view = SpriteRange::at(rect);
    let point_view = Point2::at(point);
    let scene = read_u32(G_BG_SCENE) as usize;
    let camera = DBgParameter::at(scene);
    let sum_x = (point_view.x() + rect_view.unk_0()) - rect_view.unk_8();
    // observed: `0x80082240` receives the raw point x (`f1` is still the
    // `lfs` of `point`), not the summed coordinate.
    let x = sum_x - bg_scene_wrap_x(point_view.x(), scene);
    let z = (rect_view.unk_c() + (point_view.y() + rect_view.unk_4()))
        - camera.y();
    if x + read_f32(W94_F_SPRITE_MARGIN) * rect_view.unk_8() < read_f32(W94_F_SCREEN_X)
        || camera.width() < x
    {
        return 1;
    }
    if read_f32(W94_F_SCREEN_X) < z - read_f32(W94_F_SPRITE_MARGIN) * rect_view.unk_c()
        || z < -camera.height()
    {
        return 1;
    }
    0
}

// ---------------------------------------------------------------------------
// 0x800B37E0
// ---------------------------------------------------------------------------

/// Rescales a two-word point to the current screen aspect ratio.
///
/// `0x801DD1D0` selects the wide-screen divisor pair; `mode != 0` replaces the
/// screen-width numerator with the fixed `0x6AF0` constant. The two divisors are
/// then applied to the point in place.
///
/// # Original
/// - Ghidra: `FUN_800b37e0` at `0x800B37E0` (228 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b37e0_FUN_800b37e0.c`
/// - observed: `cVar3 = thunk_FUN_801dd1d0();`, the four divisions, the
///   `CONCAT44(0x43300000, (uint)*(ushort *)(**(int **)(unaff_r13 + -0x5200) +
///   6))` conversion and the two `*param_1` stores.
///
/// # Arguments
/// - `point`: two `f32` values, scaled in place (x, y).
/// - `mode`: when non-zero, uses the fixed y numerator instead of the screen
///   width.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `point[0]` and `point[1]`.
///
/// # Safety
/// `point` must be writable for eight bytes; the display object at
/// [`W94_G_DISPLAY_INFO`] must be live.
///
/// # Confidence
/// medium - the divisions and the branch are literal; the flag returned by
/// `0x801DD1D0` and the unit of the four divisors are inferred.
pub unsafe fn d_game_com_get_lyt_to2_d_eff(point: usize, mode: i32) {
    let point_view = Point2::at(point);
    let wide = call0_ret(0x801D_D1D0) as u8;
    let (scale_x, scale_y) = if wide == 0 {
        let y = if mode == 0 {
            // The render mode is one level down: `lwz r3,-0x5200(r13); lwz r3,0(r3)`.
            let display = read_u32(read_u32(W94_G_DISPLAY_INFO) as usize) as usize;
            GXRenderModeObj::at(display).efb_height() as f32 / read_f32(W94_F_ASPECT_B)
        } else {
            read_f32(W94_F_6AF0) / read_f32(W94_F_ASPECT_B)
        };
        (read_f32(W94_F_6AF8) / read_f32(W94_F_ASPECT_A), y)
    } else {
        // The render mode is one level down: `lwz r3,-0x5200(r13); lwz r3,0(r3)`.
        let display = read_u32(read_u32(W94_G_DISPLAY_INFO) as usize) as usize;
        let y = GXRenderModeObj::at(display).efb_height() as f32 / read_f32(W94_F_ASPECT_D);
        (read_f32(W94_F_6AF8) / read_f32(W94_F_ASPECT_C), y)
    };
    point_view.set_x(point_view.x() / scale_x);
    point_view.set_y(point_view.y() / scale_y);
}

// ---------------------------------------------------------------------------
// 0x800B4730
// ---------------------------------------------------------------------------

/// Fills the two colour blocks once, then hands one entry of each to the
/// object's `+0x28` virtual setter.
///
/// # Original
/// - Ghidra: `FUN_800b4730` at `0x800B4730` (436 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b4730_FUN_800b4730.c`
/// - observed: the twenty literal `DAT_80358a78..DAT_80358a8b` byte stores
///   guarded by `r13-0x5732`, the twenty `DAT_80358a8c..DAT_80358a9f` stores
///   guarded by `r13-0x5731`, and the two
///   `(**(code **)(*param_1 + 0x28))(param_1, 0|2, &local_x)` calls.
///
/// # Arguments
/// - `this`: object with a `+0x28` virtual setter.
/// - `index`: entry index used with a `4`-byte stride into both blocks.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Builds both blocks on first use and calls the setter twice.
///
/// # Safety
/// `this` must hold a readable vtable whose `+0x28` slot takes
/// `(object, slot, pointer)`.
///
/// # Confidence
/// high - every byte, both guards and both virtual calls are literal.
pub unsafe fn d_game_com_player1up_color(this: usize, index: u32) {
    // unknown: the colour blocks' meaning; only the literal bytes are known.
    const BLOCK_A: [u8; 20] = [
        0xff, 0xff, 0x32, 0xff, 0xd2, 0xff, 0x00, 0xff, 0xd2, 0xf0, 0xff, 0xff, 0xff, 0xff, 0x64,
        0xff, 0xff, 0xff, 0xff, 0xff,
    ];
    const BLOCK_B: [u8; 20] = [
        0xe6, 0x00, 0x00, 0xff, 0x19, 0x7d, 0x0a, 0xff, 0x1e, 0x2d, 0xf0, 0xff, 0xff, 0xbe, 0x00,
        0xff, 0xff, 0xbe, 0xff, 0xff,
    ];

    if read_u8(W94_B_COLOUR_A_READY) == 0 {
        for (offset, value) in BLOCK_A.iter().enumerate() {
            DatW94BColourA::at(W94_B_COLOUR_A).set_unk_0_by_1(offset, *value);
        }
        write_u8(W94_B_COLOUR_A_READY, 1);
    }
    if read_u8(W94_B_COLOUR_B_READY) == 0 {
        for (offset, value) in BLOCK_B.iter().enumerate() {
            DatW94BColourB::at(W94_B_COLOUR_B).set_unk_0_by_1(offset, *value);
        }
        write_u8(W94_B_COLOUR_B_READY, 1);
    }

    let vtable = read_u32(this) as usize;
    let setter = read_u32(vtable + crate::game::vslot::NW4R_LYT_PANE_SET_VTX_COLOR) as usize;
    let mut value = crate::platform::GuestLocal::new( DatW94BColourA::at(W94_B_COLOUR_A).unk_0_by_4(index as usize));
    platform::call3(setter, this as u32, 0, ((value.as_mut_ptr() as *mut u32)) as u32);
    *value = DatW94BColourB::at(W94_B_COLOUR_B).unk_0_by_4(index as usize);
    platform::call3(setter, this as u32, 2, ((value.as_mut_ptr() as *mut u32)) as u32);
}

// ---------------------------------------------------------------------------
// 0x800B2EB0 / 0x800B2EC0 / 0x800B2ED0 / 0x800B2EE0 / 0x800B2F00
// ---------------------------------------------------------------------------

/// Stores a word in the scale record at `0x80429F44`.
///
/// # Original
/// - Ghidra: `FUN_800b2eb0` at `0x800B2EB0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2eb0_FUN_800b2eb0.c`
/// - observed: `*(undefined4 *)(unaff_r13 + -0x573c) = param_1;`.
///
/// # Arguments
/// - `value`: word to store.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes [`W50_F_SCALE_RECORD`].
///
/// # Safety
/// None; the target is a static word.
///
/// # Confidence
/// high - one store to a named small-data address.
pub unsafe fn d_game_com_set_random_seed(value: u32) {
    write_u32(W50_F_SCALE_RECORD, value);
}

/// Reads the word stored in the scale record at `0x80429F44`.
///
/// # Original
/// - Ghidra: `FUN_800b2ec0` at `0x800B2EC0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2ec0_FUN_800b2ec0.c`
/// - observed: `return *(undefined4 *)(unaff_r13 + -0x573c);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// The word at [`W50_F_SCALE_RECORD`].
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the source is a static word.
///
/// # Confidence
/// high - one load from a named small-data address.
pub unsafe fn d_game_com_get_random_seed() -> u32 {
    read_u32(W50_F_SCALE_RECORD)
}

/// Stores a word in the scale record through `0x80161460`.
///
/// # Original
/// - Ghidra: `FUN_800b2ed0` at `0x800B2ED0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2ed0_FUN_800b2ed0.c`
/// - observed: `FUN_80161460(unaff_r13 + -0x573c,param_1);`.
///
/// # Arguments
/// - `value`: word handed to the setter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call on the scale-record setter.
///
/// # Safety
/// `0x80161460` must accept the record address and one word.
///
/// # Confidence
/// high - the call and both arguments are literal.
pub unsafe fn d_game_com_get_random(value: u32) -> u32 {
    platform::call2(0x8016_1460, W50_F_SCALE_RECORD as u32, value)
}

/// Stores a word in the scale record through `0x80161460`.
///
/// A byte-for-byte duplicate of [`d_game_com_get_random`]: the link step kept both
/// copies, so both are translated.
///
/// # Original
/// - Ghidra: `FUN_800b2ee0` at `0x800B2EE0` (12 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2ee0_FUN_800b2ee0.c`
/// - observed: `FUN_80161460(unaff_r13 + -0x573c,param_1);`.
///
/// # Arguments
/// - `value`: word handed to the setter.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call on the scale-record setter.
///
/// # Safety
/// `0x80161460` must accept the record address and one word.
///
/// # Confidence
/// high - the call and both arguments are literal.
pub unsafe fn d_game_com_rnd_int(value: u32) -> u32 {
    platform::call2(0x8016_1460, W50_F_SCALE_RECORD as u32, value)
}

/// Flushes the scale record through `0x80161490`.
///
/// # Original
/// - Ghidra: `FUN_800b2f00` at `0x800B2F00` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b2f00_FUN_800b2f00.c`
/// - observed: `FUN_80161490(unaff_r13 + -0x573c);`.
///
/// # Arguments
/// None.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One call on `0x80161490` with the record address.
///
/// # Safety
/// `0x80161490` must accept the record address.
///
/// # Confidence
/// high - the call and its argument are literal.
pub unsafe fn d_game_com_rnd() {
    platform::call1(0x8016_1490, W50_F_SCALE_RECORD as u32);
}

// ---------------------------------------------------------------------------
// 0x800B53A0
// ---------------------------------------------------------------------------

/// Is the "back" button pressed on controller `param`? Asks for button mask
/// `0x200`, or `0x600` when `+0x10` of the connect object is not zero.
///
/// The slot table behind `r13-0x5658` is indexed by `index`; when the pointed
/// record's `+0x10` word is zero the record is only brought up to `0x200`,
/// otherwise it receives `0x600`. The call is the record's `+0x20` vtable slot.
///
/// # Original
/// - Ghidra: `FUN_800b53a0` at `0x800B53A0` (92 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b53a0_FUN_800b53a0.c`
/// - observed: `if (*(int *)(*(int *)(*(int *)(unaff_r13 + -0x5658) +
///   param_1 * 4 + 4) + 0x10) == 0)` selects the `0x200` call, else the
///   `0x600` call; both go through `*(int *)(&DAT_80377c88)[param_1] + 0x20`.
///
/// # Arguments
/// - `index`: slot index into both tables.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One virtual call on the indexed record.
///
/// # Safety
/// Both tables must hold at least `index + 1` pointers and the selected
/// record's `+0x20` slot must take `(record, priority)`.
///
/// # Confidence
/// medium - the guard and both priorities are literal; the table roles are
/// inferred from the `+0x10` loaded flag and the two constants.
pub unsafe fn d_game_com_chk_cancel_button(index: i32) -> u32 {
    let manager = read_u32(W100_G_SLOT_TABLE) as usize;
    let slot =
        read_u32(manager + DRemoconMng::OFFSET_CONNECTS + index as usize * 4) as usize;
    let record = read_u32(W100_SLOT_RECORDS + index as usize * 4) as usize;
    let vtable = read_u32(record) as usize;
    let priority = if DRemoconMngDConnect::at(slot).unk_10() == 0 { 0x200 } else { 0x600 };
    platform::call2(read_u32(vtable + 0x20) as usize, record as u32, priority)
}

// ---------------------------------------------------------------------------
// 0x800B3000
// ---------------------------------------------------------------------------

/// Rotates a two-component vector by a `s16` angle.
///
/// The angle is scaled by `r2-0x6B0C`, then evaluated through the sine
/// (`0x80237BD0`) and cosine (`0x80237C40`) helpers. The cosine term is added
/// to `out[1]` and the sine term is subtracted from `out[0]`.
///
/// # Original
/// - Ghidra: `FUN_800b3000` at `0x800B3000` (192 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b3000_FUN_800b3000.c`
/// - observed: `dVar5 = (double)FUN_80237bd0(...)`, `dVar6 =
///   (double)FUN_80237c40(...)`, `param_3[1] = (float)(param_1 * dVar5) +
///   (float)(param_2 * dVar6);` and `*param_3 = (float)(param_1 * dVar6) -
///   (float)(param_2 * dVar5);`.
///
/// # Arguments
/// - `first`: first vector component (the `f1` double).
/// - `second`: second vector component (the `f2` double).
/// - `out`: two-float destination.
/// - `angle`: the `s16` rotation angle at `param_4`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats at `out`.
///
/// # Safety
/// `out` must be writable for eight bytes.
///
/// # Confidence
/// medium - the four products are literal; the `s16` argument reaches the
/// arithmetic through a paired-single `GQR3` default-mode conversion, which is
/// reproduced as a plain `i16` to `f32` cast (the same reading as
/// [`stage_circle_wrap`]).
pub unsafe fn d_game_com_calc_xy(first: f64, second: f64, out: usize, angle: i16) {
    // `sth` then `psq_l ..,1,3`: the angle is widened unsigned.
    let radians = (read_f32(W104_F_6B0C) * angle as u16 as f32) as f64;
    let sine = call1_f64(W104_TRIG_SIN, radians);
    let cosine = call1_f64(W100_TRIG_COS, radians);
    write_f32(out + 4, (first * sine) as f32 + (second * cosine) as f32);
    write_f32(out, (first * cosine) as f32 - (second * sine) as f32);
}

// ---------------------------------------------------------------------------
// 0x800B33D0
// ---------------------------------------------------------------------------

/// Converts a two-word point into screen-relative units.
///
/// [`d_game_com_get_disp_center_x`] and [`d_game_com_get_disp_center_y`] supply the camera offsets that are
/// subtracted from `point[0]`/`point[1]`. The x divisor is `[owner+0x40] /
/// r2-0x6AF8`; the y divisor is `[owner+0x44]` over the display width (or the
/// wide-screen word) times `r2-0x6AF4`. `0x801DD1D0` picks the branch.
///
/// # Original
/// - Ghidra: `FUN_800b33d0` at `0x800B33D0` (248 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b33d0_FUN_800b33d0.c`
/// - observed: `dVar4 = [owner+0x40] / [r2-0x6af8]`, the two
///   `(double)*param_1 - dVar3` stores, `cVar2 = thunk_FUN_801dd1d0();`, the
///   `[r2-0x6af4] * (ushort)(display+4)` form and the two divisions.
///
/// # Arguments
/// - `point`: two `f32` values, rescaled in place.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes both floats of `point`.
///
/// # Safety
/// `point` must be writable for eight bytes and the display object behind
/// [`W94_G_DISPLAY_INFO`] must be live.
///
/// # Confidence
/// medium - every division and both branches are literal; the display pair and
/// the role of `0x801DD1D0` are the same as in [`d_game_com_get_lyt_to2_d_eff`].
pub unsafe fn d_game_com_get_glb_pos_to_lyt(point: usize) {
    let point_view = Point2::at(point);
    let owner = read_u32(W104_G_SCREEN_OWNER) as usize;
    let camera = DBgParameter::at(owner);
    let scale_x = camera.width() / read_f32(W94_F_6AF8);
    point_view.set_x((point_view.x() as f64 - d_game_com_get_disp_center_x()) as f32);
    point_view.set_y((point_view.y() as f64 - d_game_com_get_disp_center_y()) as f32);
    let wide = call0_ret(0x801D_D1D0) as u8;
    // The render mode is one level down: `lwz r3,-0x5200(r13); lwz r3,0(r3)`.
    let display = read_u32(read_u32(W94_G_DISPLAY_INFO) as usize) as usize;
    let scale_y = if wide == 0 {
        camera.height() / (read_f32(W104_F_6AF4) * GXRenderModeObj::at(display).fb_width() as f32)
    } else {
        camera.height() / GXRenderModeObj::at(display).efb_height() as f32
    };
    point_view.set_x(point_view.x() / scale_x);
    point_view.set_y(point_view.y() / scale_y);
}
