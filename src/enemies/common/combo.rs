//! `dEnCombo_c`: 7 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x8009F5F0
// ---------------------------------------------------------------------------

/// Returns the match index stored at `+0x1080` after arming animation slot `8`.
///
/// # Original
/// - Ghidra: `FUN_8009f5f0` at `0x8009F5F0` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f5f0_FUN_8009f5f0.c`
/// - observed: `FUN_800581b0(param_1,8);` then
///   `return (int)*(char *)(param_1 + 0x1080);`.
///
/// # Arguments
/// - `this`: actor carrying the `+0x1080` index byte.
///
/// # Returns
/// The sign-extended `+0x1080` byte; callers compare it against `-1`
/// ([`d_en_set_fumi_combo_score`]).
///
/// # Side effects
/// One `0x800581B0` call with slot `8`.
///
/// # Safety
/// `this + 0x1080` must be readable.
///
/// # Confidence
/// high - both statements are literal and the caller's `-1 < index` test
/// confirms the signed byte.
pub unsafe fn d_en_combo_calc_pl_fumi_cnt(this: usize) -> i32 {
    platform::call2(0x8005_81B0, this as u32, 8);
    read_u8(this + 0x1080) as i8 as i32
}

// ---------------------------------------------------------------------------
// 0x8009F630
// ---------------------------------------------------------------------------

/// Returns the match index through the two model vtable slots.
///
/// # Original
/// - Ghidra: `FUN_8009f630` at `0x8009F630` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f630_FUN_8009f630.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 0x60) + 0x3ec))(param_1,8);`
///   then `cVar1 = (**(code **)(*(int *)(param_1 + 0x60) + 1000))(param_1);`
///   and `return (int)cVar1;`.
///
/// # Arguments
/// - `this`: actor whose `+0x60` vtable carries the two model slots.
///
/// # Returns
/// The sign-extended byte returned by the `+0x3E8` slot.
///
/// # Side effects
/// Two virtual calls; the first arms slot `8`.
///
/// # Safety
/// `this + 0x60` must be a live vtable with callable `+0x3EC`/`+0x3E8` slots.
///
/// # Confidence
/// high - both slot numbers, the `8` and the sign extension are literal.
pub unsafe fn d_en_combo_calc_pl_star_cnt(this: usize) -> i32 {
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    platform::call2(read_u32(vtable + 0x3EC) as usize, this as u32, 8);
    let vtable = read_u32(this + crate::game::layouts::DActor::OFFSET_VPTR) as usize;
    let value = platform::call1(read_u32(vtable + 0x3E8) as usize, this as u32);
    value as u8 as i8 as i32
}

// ---------------------------------------------------------------------------
// 0x8009F690
// ---------------------------------------------------------------------------

/// Returns the second match index stored at `+0x1082` after arming slot `8`.
///
/// # Original
/// - Ghidra: `FUN_8009f690` at `0x8009F690` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f690_FUN_8009f690.c`
/// - observed: `FUN_80058260(param_1,8);` then
///   `return (int)*(char *)(param_1 + 0x1082);`.
///
/// # Arguments
/// - `this`: actor carrying the `+0x1082` index byte.
///
/// # Returns
/// The sign-extended `+0x1082` byte.
///
/// # Side effects
/// One `0x80058260` call with slot `8`.
///
/// # Safety
/// `this + 0x1082` must be readable.
///
/// # Confidence
/// high - the body is the literal sibling of [`d_en_combo_calc_pl_fumi_cnt`].
pub unsafe fn d_en_combo_calc_pl_combo_cnt(this: usize) -> i32 {
    platform::call2(0x8005_8260, this as u32, 8);
    read_u8(this + 0x1082) as i8 as i32
}

// ---------------------------------------------------------------------------
// 0x8009F710
// ---------------------------------------------------------------------------

/// Looks up the `u32` at `index` in the table selected by the kind word.
///
/// # Original
/// - Ghidra: `FUN_8009f710` at `0x8009F710` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f710_FUN_8009f710.c`
/// - observed: `if ((int)param_2 < 0) return 0xffffffff;`, the `8 < param_2`
///   clamp, `*param_1 != 1` / `!= 2` returns `0xffffffff`, and the two
///   `*(undefined4 *)(param_2 * 4 + -0x7fd0faec)` /
///   `(param_2 * 4 + -0x7fd0fac8)` loads, i.e. `0x802F0514` and `0x802F0538`.
///
/// # Arguments
/// - `this`: record whose first word is the kind (`1` or `2`).
/// - `index`: table index; negative values and values above `8` are rejected or
///   clamped.
///
/// # Returns
/// The table word, or `0xFFFFFFFF` for a negative index or unknown kind.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this` must be readable for four bytes and the two tables must be mapped.
///
/// # Confidence
/// high - the clamp, the two kinds and both table base addresses are literal.
pub unsafe fn d_en_combo_get_combo_score(this: usize, index: u32) -> u32 {
    if (index as i32) < 0 {
        return 0xFFFF_FFFF;
    }
    let index = if index > 8 { 8 } else { index };
    match read_u32(this) {
        1 => crate::game::layouts::AgTblW92TKind1::at(W92_T_KIND1).item_0(index as usize),
        2 => crate::game::layouts::AgTblW92TKind2::at(W92_T_KIND2).item_0(index as usize),
        _ => 0xFFFF_FFFF,
    }
}

// ---------------------------------------------------------------------------
// 0x8009F770
// ---------------------------------------------------------------------------

/// Dispatches the kind-specific launch call and ignores its other arguments.
///
/// # Original
/// - Ghidra: `FUN_8009f770` at `0x8009F770` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f770_FUN_8009f770.c`
/// - observed: `if (param_3 < 0) return;`, `*param_1 == 2` selecting
///   `FUN_800e22f0((double)*(float *)(unaff_r2 + -0x63f8),(double)*(float
///   *)(unaff_r2 + -0x63f4),*(undefined4 *)(unaff_r13 + -0x5630))`, and
///   `*param_1 == 1` selecting the same call on `0x800e20a0`; any other kind
///   returns without a call.
///
/// # Arguments
/// - `this`: record whose first word is the kind.
/// - `_arg`: passed but never read by the body.
/// - `selector`: rejected when negative.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One two-float notice call for kind `1` or `2`.
///
/// # Safety
/// `this` must be readable and the notice owner slot must be live.
///
/// # Confidence
/// medium - all three calls and both kinds are literal; the two `r2` floats and
/// the unused `param_2` are noted as such.
pub unsafe fn d_en_combo_set_score(this: usize, actor: u32, selector: i32, extra: u32) {
    if selector < 0 {
        return;
    }
    let x = read_f32(W92_F_SAMPLE_X) as f64;
    let y = read_f32(W69_F_SAMPLE_Y) as f64;
    let owner = read_u32(W69_G_NOTICE_OWNER);
    // observed: tail calls (`b`) with `r4..r6` passed straight through.
    let score = |addr: usize| {
        let f = crate::platform::guest_fn!(addr, fn(f64, f64, u32, u32, i32, u32));
        f(x, y, owner, actor, selector, extra)
    };
    match read_u32(this) {
        2 => score(0x800E_22F0),
        1 => score(0x800E_20A0),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// 0x8009F6D0
// ---------------------------------------------------------------------------

/// Looks up the descriptor of the object's kind id.
///
/// The `+0x00` word of the argument is used as a table index into
/// `0x802F0508`.
///
/// # Original
/// - Ghidra: `FUN_8009f6d0` at `0x8009F6D0` (24 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f6d0_FUN_8009f6d0.c`
/// - observed: `return *(undefined4 *)(&DAT_802f0508 + *param_1 * 4);`.
///
/// # Arguments
/// - `id_record`: object whose `+0x00` word is the table index.
///
/// # Returns
/// The word at `0x802F0508 + index * 4`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `id_record` must be readable and the index must select a valid table entry.
///
/// # Confidence
/// high - one indexed load; `// inferred:` the table holds one descriptor per
/// kind id.
pub unsafe fn d_en_combo_get_damage_score(id_record: usize) -> u32 {
    crate::game::layouts::AgTblW99Table802f0508::at(W99_TABLE_802F0508).item_0(read_u32(id_record) as usize)
}

// ---------------------------------------------------------------------------
// 0x8009F6F0
// ---------------------------------------------------------------------------

/// Clamps a count to the eight-entry limit.
///
/// # Original
/// - Ghidra: `FUN_8009f6f0` at `0x8009F6F0` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8009f6f0_FUN_8009f6f0.c`
/// - observed: `if (8 < param_2) { param_2 = 8; } return param_2;`.
///
/// # Arguments
/// - `_unused`: first argument; the export never reads it.
/// - `count`: count to clamp.
///
/// # Returns
/// `count` when it is `<= 8`, otherwise `8`. Negative values pass through.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; no memory is touched.
///
/// # Confidence
/// high - one comparison and one constant.
pub unsafe fn d_en_combo_get_quake_score(_unused: u32, count: i32) -> i32 {
    if count > 8 {
        8
    } else {
        count
    }
}
