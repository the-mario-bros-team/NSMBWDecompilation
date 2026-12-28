//! `daFarBG_c`: 35 functions.
//!
//! Moved from `src/game/worldmap.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SFarBgEffectS;
use crate::game::layouts::SArchiveCellS;
use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DActor, DBaseActor, DBg, DaFarBG, DaFarBGCMdlDataT, FBase, FBaseStageFieldsS, MVec2, MVec3, SFarBgCellGroupS, SFarBgCellS, SFarBgGridS, SFarBgParamNodeS, SFarBgQuadS, SFarBgRowGroupS, SFarBgTileS, SResDictNodeS, SSceneColliderS};
use crate::game::worldmap::*;


/// Applies the volcano effect to one of the actor's embedded sub-objects.
///
/// The sub-object is selected as `actor + index * 0x114 + 0x18`. Its virtual
/// slot `+0xA0` is called with `(object, "Wm_bg_volcano", 0, arg, 0, 0)`; the
/// byte result is stored at `actor + index + 0x12` and returned.
///
/// # Original
/// - Ghidra: `FUN_80119180` at `0x80119180` (96 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80119180_FUN_80119180.c`
///
/// # Arguments
/// * `actor` - WorldMap actor owning the sub-object array.
/// * `arg` - fourth argument forwarded to the virtual method.
/// * `index` - sub-object index; stride `0x114`.
///
/// # Returns
/// The virtual method's low byte.
///
/// # Side effects
/// One virtual call and one byte store.
///
/// # Safety
/// `actor + index*0x114 + 0x18` must be a live object with a readable vtable
/// and a callable `+0xA0` slot.
///
/// # Confidence
/// high - the index arithmetic, call arguments, and store are explicit.
pub unsafe fn wm_volcano_effect_apply(actor: usize, arg: u32, index: usize) -> u8 {
    let object = actor + index * 0x114 + 0x18;
    let result = vcall6(
        object,
        0xA0,
        WM_NAME_BG_VOLCANO as u32,
        0,
        arg,
        0,
        0,
    ) as u8;
    crate::game::layouts::RecWmVolcanoEffectApplyActor::at(actor as usize).set_unk_12(index, result);
    result
}

/// Publishes the screen globals and enters the background init chain.
///
/// Writes the `720x768` screen extents and their halves into the `r13` block,
/// then asks `0x80116110` for the grid configuration. On success it starts
/// the `0x8016A960` transition and runs the four `0x80117DC0`/`0x801183B0`
//// `0x80118450` init steps.
///
/// # Original
/// - Ghidra: `FUN_80115D10` at `0x80115D10` (172 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80115d10_FUN_80115d10.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// `1` on success, `2` when the grid configuration fails.
///
/// # Side effects
/// Writes four `r13` floats, the `+0x38E` byte and starts the transition.
///
/// # Safety
/// `object` must be live and its `+0x39C` component initialized.
///
/// # Confidence
/// medium - all calls and stores are literal; the `r13` block role as screen
/// extents is inferred from the `720`/`768` values and their halving.
pub unsafe fn da_far_bg_create(object: usize) -> u32 {
    let width = read_f32(W89_R2_5C18_720);
    let height = read_f32(W89_R2_5C14_768);
    let half = read_f32(W89_R2_5C10_HALF);
    write_f32(W89_SDA_5388_WIDTH, width);
    write_f32(W89_SDA_5380_HEIGHT, height);
    write_f32(W89_SDA_5384_HALF_WIDTH, width * half);
    write_f32(W89_SDA_537C_HALF_HEIGHT, height * half);
    if platform::call1(W89_FUN_80116110, object as u32) == 0 {
        return 2;
    }
    platform::call6(
        W89_FUN_8016A960,
        (object + DaFarBG::OFFSET_UNK_39C) as u32,
        0xFFFF_FFFF,
        platform::read_u32(W89_DATA_80377C48),
        0,
        0x20,
        0,
    );
    platform::call1(W89_FUN_80117DC0, object as u32);
    platform::call1(W89_FUN_8016A9B0, (object + DaFarBG::OFFSET_UNK_39C) as u32);
    platform::call1(W89_FUN_801183B0, object as u32);
    platform::call1(W89_FUN_80118450, object as u32);
    crate::game::layouts::DActor::at(object as usize).set_exec_stop_mask(0);
    1
}

/// Sets up one tile record, optionally initialising its child object.
///
/// # Original
/// - Ghidra: `FUN_80116050` at `0x80116050` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116050_FUN_80116050.c`
///
/// # Arguments
/// * `object` - course-background owner.
/// * `source` - record whose first word is the tile object and whose
///   `+0x14` byte is the "present" flag.
///
/// # Returns
/// `0` when the present flag is clear, `1` after setup.
///
/// # Side effects
/// Builds a 48-byte scratch record, may call `0x80118860` and may call the
/// tile object's vtable slot `+0x14`.
///
/// # Safety
/// `source` and `object + 0x4E4` must be readable; the tile object must be
/// live when the present flag is set.
///
/// # Confidence
/// medium - the record layout is literal, but the vtable receiver and the
/// stack record's consumer are inferred from the call shape.
pub unsafe fn da_far_bg_entry_model(object: usize, source: usize) -> u32 {
    let far_bgc_mdl_data_t = DaFarBGCMdlDataT::at(source);
    if DaFarBGCMdlDataT::at(source).present() == 0 {
        return 0;
    }
    let mut scratch = crate::platform::GuestLocal::new( [0u8; 48]);
    platform::call2(
        W89_FUN_8016A180,
        far_bgc_mdl_data_t.unk_0(),
        scratch.as_mut_ptr() as u32,
    );
    let index = DaFarBG::at(object).unk_4e4() as usize;
    if crate::game::layouts::GlbW89DataAt80375462::at(W89_DATA_80375462 as usize).unk_0(index) == 0 {
        platform::call2(W89_FUN_80118860, object as u32, far_bgc_mdl_data_t.unk_0());
    }
    if crate::game::layouts::GlbW89DataAt8037545f::at(W89_DATA_8037545F as usize).unk_0(index) == 0 {
        let tile = far_bgc_mdl_data_t.unk_0() as usize;
        let _ = vcall0(tile, 0x14);
    }
    1
}

/// Builds the `bgA`/`bgB` resource names for one course id.
///
/// Uses the incoming `r3` as the object whose `+0x4E4` selects the `bgA` or
/// `bgB` name family and the incoming `r4` as the format argument.
///
/// # Original
/// - Ghidra: `FUN_80116340` at `0x80116340` (232 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116340_FUN_80116340.c`
/// - Removed: the `0x802DCD70`/`0x802DCDBC` prologue and epilogue pair
///   (`_savegpr_26`/`_restgpr_26`); the incoming `r3`/`r4` are the object and
///   format argument the export printed as that helper's "return", and the
///   trailing `bl` at `+0xD4` is the epilogue.
///
/// # Arguments
/// * `owner` - object whose `+0x4E4` selects the name family (incoming `r3`).
/// * `format_arg` - format argument passed to `0x802E17DC` (incoming `r4`).
/// * `layout` - receives the `bgX_%04X` name.
/// * `model` - receives the `g3d_bgX_%04X.brres` name.
/// * `archive` - receives the second `bgX_%04X` name.
///
/// # Returns
/// The result of `0x800DF180` left in `r3` by the final call.
///
/// # Side effects
/// Calls `0x802E17DC` three times, then `0x800DF180(loader + 4, ...)`.
///
/// # Safety
/// The three output buffers must be writable; the loader record must be live.
///
/// # Confidence
/// medium - the register roles are literal; only the semantics of the two
/// forwarding words (object pointer vs. format argument) are inferred from use.
pub unsafe fn da_far_bg_get_res(
    owner: usize,
    format_arg: u32,
    layout: u32,
    model: u32,
    archive: u32,
) -> u32 {
    let mode = DaFarBG::at(owner).unk_4e4();
    let loader = platform::read_u32(W89_SDA_5648) as usize;
    let formats = match mode {
        0 => [W89_STR_BGA, W89_STR_BGA_BRRES, W89_STR_BGA],
        1 => [W89_STR_BGB, W89_STR_BGB_BRRES, W89_STR_BGB],
        _ => return platform::call3(W89_FUN_800DF180, (loader + 4) as u32, layout, model),
    };
    // Each formatter only reloads r3..r5. Preserve the preceding result in f1.
    #[cfg(feature = "guest-memory")]
    let mut f1 = None;
    for (dst, format) in [layout, model, archive].into_iter().zip(formats) {
        #[cfg(feature = "guest-memory")]
        {
            let result = platform::call_registers(
                W89_FUN_802E17DC,
                &[dst, format as u32, format_arg],
                f1.as_slice(),
            )
            .expect("far background format");
            f1 = Some(result.f1);
        }
        #[cfg(not(feature = "guest-memory"))]
        platform::call3(W89_FUN_802E17DC, dst, format as u32, format_arg);
    }
    #[cfg(feature = "guest-memory")]
    {
        platform::call_registers(
            W89_FUN_800DF180,
            &[(loader + 4) as u32, layout, model],
            f1.as_slice(),
        )
        .expect("far background archive")
        .r3
    }
    #[cfg(not(feature = "guest-memory"))]
    {
        platform::call3(W89_FUN_800DF180, (loader + 4) as u32, layout, model)
    }
}

/// Classifies how three grid ids agree.
///
/// Returns `0` for any missing id (except the `0,0,0` case, which also yields
/// `0`), `5` when all three agree, `1..4`/`6` for the partial agreement cases
/// and `7` when all three differ but are non-zero.
///
/// # Original
/// - Ghidra: `FUN_80116930` at `0x80116930` (256 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116930_FUN_80116930.c`
///
/// # Arguments
/// * `_object` - unused by the export.
/// * `a`, `b`, `c` - the three grid ids.
///
/// # Returns
/// One of `0..=7`, as enumerated above.
///
/// # Side effects
/// None.
///
/// # Safety
/// Pure integer function.
///
/// # Confidence
/// high - the whole decision tree is literal.
pub unsafe fn da_far_bg_get_repeat_type(_object: usize, a: i32, b: i32, c: i32) -> u32 {
    if (a == 0 && c == 0) || b == 0 {
        return 0;
    }
    if a == b && b == c {
        return 5;
    }
    if a == b && (b != c && c != 0) {
        return 1;
    }
    if b == c && (a != b && a != 0) {
        return 2;
    }
    if c == 0 && (a != b && a != 0) {
        return 3;
    }
    if a == 0 && (c != b && c != 0) {
        return 4;
    }
    if a == c && (a != 0 && c != 0) {
        return 6;
    }
    if a != 0 && (b != 0 && c != 0) {
        return 7;
    }
    0
}

/// Stores the two grid records returned by `0x80081C40(0/1)`.
///
/// # Original
/// - Ghidra: `FUN_80116A30` at `0x80116A30` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116a30_FUN_80116a30.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80081C40(0)` and `0x80081C40(1)` and stores both results.
///
/// # Safety
/// `object + 0x3BC .. +0x3C4` must be writable.
///
/// # Confidence
/// high - the two calls, the arguments and the stores are literal.
pub unsafe fn da_far_bg_set_bg_data_p(object: usize) {
    let first = platform::call1(W89_FUN_80081C40, 0);
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_3bc(first);
    let second = platform::call1(W89_FUN_80081C40, 1);
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_3c0(second);
}

/// Returns the float selected by the halfword at `grid + 2`.
///
/// # Original
/// - Ghidra: `FUN_80116A70` at `0x80116A70` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116a70_FUN_80116a70.c`
///
/// # Arguments
/// * `object` - course-background object.
/// * `variant` - `0` selects the current-player grid, non-zero the other one.
///
/// # Returns
/// The table float promoted to `f64`; index `0xFFFF` collapses to entry `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The selected grid record must be live and readable through `+2`.
///
/// # Confidence
/// high - the selector, the `0xFFFF` guard and the table read are literal.
pub unsafe fn da_far_bg_get_h_scroll_spd_ratio(object: usize, variant: i32) -> f64 {
    let grid = if variant == 0 {
        platform::call1(W89_FUN_80118D80, object as u32)
    } else {
        platform::call1(W89_FUN_80118DA0, object as u32)
    } as usize;
    let mut index = SFarBgGridS::at(grid as usize).table_index_a() as usize;
    if index == 0xFFFF {
        index = 0;
    }
    crate::game::layouts::GlbW89TblAt802f4bb8::at(W89_TBL_802F4BB8 as usize).unk_0(index) as f64
}

/// Returns the float selected by the halfword at `grid + 4`.
///
/// # Original
/// - Ghidra: `FUN_80116AC0` at `0x80116AC0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116ac0_FUN_80116ac0.c`
///
/// # Arguments
/// * `object` - course-background object.
/// * `variant` - `0` selects the current-player grid, non-zero the other one.
///
/// # Returns
/// The table float promoted to `f64`; index `0xFFFF` collapses to entry `0`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The selected grid record must be live and readable through `+4`.
///
/// # Confidence
/// high - identical to [`da_far_bg_get_h_scroll_spd_ratio`] with the `+4` halfword.
pub unsafe fn da_far_bg_get_v_scroll_spd_ratio(object: usize, variant: i32) -> f64 {
    let grid = if variant == 0 {
        platform::call1(W89_FUN_80118D80, object as u32)
    } else {
        platform::call1(W89_FUN_80118DA0, object as u32)
    } as usize;
    let mut index = SFarBgGridS::at(grid as usize).table_index_b() as usize;
    if index == 0xFFFF {
        index = 0;
    }
    crate::game::layouts::GlbW89TblAt802f4bb8::at(W89_TBL_802F4BB8 as usize).unk_0(index) as f64
}

/// Returns the world field selected by configuration `+0x4E0`.
///
/// Configurations `2`/`3` return the `0x8FE6C` field, configurations
/// `1`/`4`/`5`/`6`/`7` return `0x8FE70`, and anything else returns zero.
///
/// # Original
/// - Ghidra: `FUN_80116B10` at `0x80116B10` (156 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116b10_FUN_80116b10.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// The selected world field promoted to `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The `r13 - 0x58B0` world pointer must be live.
///
/// # Confidence
/// high - the eight-way state dispatch and each field read are literal.
pub unsafe fn da_far_bg_get_scroll_base_y(object: usize) -> f64 {
    let state = DaFarBG::at(object).unk_4e0();
    let world = platform::read_u32(W89_SDA_58B0) as usize;
    let value = match state {
        2 | 3 => DBg::at(world as usize).area_top(),
        1 | 4 | 5 | 6 | 7 => DBg::at(world as usize).area_bottom(),
        _ => read_f32(W89_R2_5C1C_ZERO),
    };
    value as f64
}

/// Maps configuration `+0x4E0` to a small size class.
///
/// The export tests `2 < state - 4` with unsigned arithmetic, so states `4..7`
/// fall through to `0`; states `2`/`3` return `1` and state `7` returns `2`.
///
/// # Original
/// - Ghidra: `FUN_80116BB0` at `0x80116BB0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116bb0_FUN_80116bb0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// `0`, `1` or `2`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object + 0x4E0` must be readable.
///
/// # Confidence
/// high - the unsigned range test was reduced to the equivalent state match.
pub unsafe fn da_far_bg_get_scroll_base_type(object: usize) -> u32 {
    match DaFarBG::at(object).unk_4e0() {
        2 | 3 => 1,
        7 => 2,
        _ => 0,
    }
}

/// Places one grid cell from the configuration and the cell index.
///
/// # Original
/// - Ghidra: `FUN_80116C00` at `0x80116C00` (276 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116c00_FUN_80116c00.c`
///
/// # Arguments
/// * `speed` - per-cell step as `f64`.
/// * `object` - course-background object.
/// * `cell` - cell index along the axis.
/// * `count` - number of cells on that axis.
///
/// # Returns
/// The new coordinate promoted to `f64`.
///
/// # Side effects
/// Writes the `+0x5F8` halfword cursor.
///
/// # Safety
/// `object + 0x5EC .. +0x5FA` must be readable/writable.
///
/// # Confidence
/// medium - the three formulas are literal; the `short` narrowing at `+0x5F8`
/// and the unsigned form of `cell - 1` are compiler-idiom reconstructions.
pub unsafe fn da_far_bg_get_model_base_pos_x(speed: f64, object: usize, cell: i32, count: i32) -> f64 {
    let far_bg = DaFarBG::at(object);
    let mode = far_bg.unk_5f0();
    let base = far_bg.unk_5ec();
    let mut result = read_f32(W89_R2_5C1C_ZERO) as f64;
    // observed 0x80116C28..0x80116C38: `rlwinm r6,r5,1,31,31` (the sign bit) /
    // `add` / `srawi 1` is `count / 2`, rounded toward zero.
    let half = count / 2;
    if mode == 0 {
        let step = signed_to_double(cell - half, W89_R2_5C08_BIAS) as f32;
        result = (base + (speed * step as f64) as f32) as f64;
    } else if mode == 1 {
        let step = signed_to_double((count - 1) - cell, W89_R2_5C08_BIAS) as f32;
        result = (base - (speed * step as f64) as f32) as f64;
    } else if mode == 2 {
        let step = signed_to_double(cell - 1, W89_R2_5C08_BIAS) as f32;
        result = (base + (step as f64 * speed) as f32) as f64;
    }
    if mode == 0 {
        far_bg.set_unk_5f8(half as u16);
    } else if mode == 1 {
        far_bg.set_unk_5f8((count - 1) as u16);
    } else if mode == 2 {
        far_bg.set_unk_5f8(0);
    }
    result
}

/// Computes the two layer counts from the world extents.
///
/// Divides the world width/depth by the current screen extents, rounds each
/// quotient up to the next odd number, then adds the two border cells.
///
/// # Original
/// - Ghidra: `FUN_80117A10` at `0x80117A10` (176 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80117a10_FUN_80117a10.c`
///
/// # Arguments
/// * `_object` - unused by the export.
/// * `columns` - receives `width_cells + 2`.
/// * `rows` - receives `depth_cells + 2`.
///
/// # Returns
/// `1` - the success convention.
///
/// # Side effects
/// Writes both output words.
///
/// # Safety
/// Both output pointers must be writable and the world state live.
///
/// # Confidence
/// medium - the float-to-unsigned truncation and the odd rounding are literal
/// but the extents' role as screen coverage is inferred.
pub unsafe fn da_far_bg_get_model_num_xy(_object: usize, columns: usize, rows: usize) -> u32 {
    let world = platform::read_u32(W89_SDA_58B0) as usize;
    // observed 0x80117A44/0x80117A48: both spans are converted by `fctiwz`, which is
    // signed, so a negative span keeps its two's-complement word.
    let truncate = |x: f32| {
        if x.is_nan() {
            i32::MIN as u32
        } else {
            x as i32 as u32
        }
    };
    let mut width = truncate(
        (DBg::at(world as usize).area_right() - DBg::at(world as usize).area_left())
            / read_f32(W89_SDA_5388_WIDTH),
    );
    let mut depth = truncate(
        (DBg::at(world as usize).area_top() - DBg::at(world as usize).area_bottom())
            / read_f32(W89_SDA_5380_HEIGHT),
    );
    if width == 0 {
        width = 1;
    }
    if depth == 0 {
        depth = 1;
    }
    if width & 1 == 0 {
        width += 1;
    }
    if depth & 1 == 0 {
        depth += 1;
    }
    platform::write_u32(columns, width.wrapping_add(2));
    platform::write_u32(rows, depth.wrapping_add(2));
    1
}

/// Releases a background object and optionally frees it.
///
/// # Original
/// - Ghidra: `FUN_80117C10` at `0x80117C10` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80117c10_FUN_80117c10.c`
///
/// # Arguments
/// * `object` - object to release; `0` is allowed.
/// * `free` - when positive, the allocator free runs.
///
/// # Returns
/// `object`, unchanged.
///
/// # Side effects
/// Calls `0x802B9280` when `object` is set and `free` is above zero.
///
/// # Safety
/// `object` must be null or live.
///
/// # Confidence
/// high - the guard and the call are literal.
pub unsafe fn da_far_bg_bg_data_t_destruct(object: usize, free: i32) -> usize {
    // observed 0x80117C28..0x80117C34: the only call is `bl 0x802b9280`.
    if object != 0 && free > 0 {
        platform::call1(FUN_802B9280, object as u32);
    }
    object
}

/// Returns the grid record for `object + 0x4E4 * 4 + 0x3BC`.
///
/// # Original
/// - Ghidra: `FUN_80118D80` at `0x80118D80` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118d80_FUN_80118d80.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// The word at `+0x3BC` (index `0`) or `+0x3C0` (index `1`).
///
/// # Side effects
/// None.
///
/// # Safety
/// `object + 0x3BC .. +0x4E8` must be readable.
///
/// # Confidence
/// high - the index expression and the load are literal.
pub unsafe fn da_far_bg_get_my_bg_data_p(object: usize) -> u32 {
    let index = DaFarBG::at(object).unk_4e4() as usize;
    crate::game::layouts::RecDaFarBgGetMyBgDataPObject::at(object as usize).unk_3bc(index)
}

/// Returns the opposite player's grid record.
///
/// # Original
/// - Ghidra: `FUN_80118DA0` at `0x80118DA0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118da0_FUN_80118da0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// `+0x3C0` when `+0x4E4` is `0`, otherwise `+0x3BC`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `object + 0x3BC .. +0x4E8` must be readable.
///
/// # Confidence
/// high - the two-way branch and both loads are literal.
pub unsafe fn da_far_bg_get_other_bg_data_p(object: usize) -> u32 {
    let far_bg = DaFarBG::at(object);
    if far_bg.unk_4e4() == 0 {
        far_bg.unk_3c0()
    } else {
        far_bg.unk_3bc()
    }
}

/// Dispatches one indexed tile object's vtable slot `+0xB0`.
///
/// # Original
/// - Ghidra: `FUN_801191E0` at `0x801191E0` (80 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801191e0_FUN_801191e0.c`
///
/// # Arguments
/// * `base` - array base; entries are `0x114` bytes apart.
/// * `arg` - second argument of the virtual method.
/// * `index` - tile index.
///
/// # Returns
/// The virtual method's byte result, also stored at `base + index + 0x12`.
///
/// # Side effects
/// Calls vtable slot `+0xB0` and writes one byte.
///
/// # Safety
/// The selected entry and its vtable must be live; the byte destination must
/// be writable.
///
/// # Confidence
/// medium - the vtable slot and receiver are inferred from the indirect call;
/// the address arithmetic and the byte store are literal.
pub unsafe fn da_far_bg_mdl_data_t_update_kazan_effect(base: usize, arg: u32, index: i32) -> u8 {
    let object = base + (index as usize) * 0x114 + 0x18;
    let vtable = SVtableObjectS::at(object as usize).vtable() as usize;
    let entry = platform::read_u32(vtable + crate::game::vslot::D_EF_FOLLOW_EFFECT_FOLLOW) as usize;
    let result = platform::call4(entry, object as u32, arg, 0, 0) as u8;
    platform::write_u8(base + index as usize + SFarBgTileS::OFFSET_UNK_12, result);
    result
}

/// Returns the float for the grid's `+0x12` size class.
///
/// # Original
/// - Ghidra: `FUN_8011A1A0` at `0x8011A1A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011a1a0_FUN_8011a1a0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Table entry `min(+0x12, 3)`, promoted to `f64`.
///
/// # Side effects
/// None.
///
/// # Safety
/// The selected grid record must be live.
///
/// # Confidence
/// high - the `3 < index` guard and the table read are literal.
pub unsafe fn da_far_bg_get_zoom_magnif(object: usize) -> f64 {
    let grid = platform::call1(W89_FUN_80118D80, object as u32) as usize;
    let mut index = SFarBgGridS::at(grid as usize).size_class() as usize;
    if index > 3 {
        index = 0;
    }
    crate::game::layouts::GlbW89TblAt802f4bf8::at(W89_TBL_802F4BF8 as usize).unk_0(index) as f64
}

/// Configures the course-background grid for the current variant.
///
/// Splits the `+0x04` nibble into `+0x4E4`, copies both player grid records,
/// classifies the three id halfwords into `+0x4E0`, records the `+0x480`
//// `+0x484` course dimensions, resolves the `0xD3` event object into
/// `+0x5EC`/`+0x5F0`, runs [`da_far_bg_check_resource`] and seeds the 100-entry `+0x658`
/// halfword table.
///
/// # Original
/// - Ghidra: `FUN_80116110` at `0x80116110` (548 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116110_FUN_80116110.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// `1` on success, `0` when a grid class or the `0x80119060` step fails.
///
/// # Side effects
/// Calls `0x80116A30` (argument dropped by the export), `0x80118D80`,
/// `0x80118DA0`, `0x80116930`, `0x80162D50`, `0x80119060` and
/// `0x801613A0` one hundred times; writes many fields.
///
/// # Safety
/// `object + 0x4E0..+0x658 + 200` must be writable and the scene/player state
/// read by the callees must be live.
///
/// # Confidence
/// medium - the whole ladder is literal; `0x80116A30` is printed without its
/// argument, so `object` is passed explicitly, and the `0x80119060` return is
/// read although Ghidra declares that callee `void`.
pub unsafe fn da_far_bg_initialize(object: usize) -> u32 {
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_4e4(FBase::at(object).params() & 0xF);
    platform::call1(W94_FUN_80116A30, object as u32);
    // observed: the export repeats the same getter three times; it is pure.
    let grid = da_far_bg_get_my_bg_data_p(object);
    let class = platform::call4(
        W94_FUN_80116930,
        object as u32,
        SFarBgGridS::at(grid as usize).bg_id_a() as u32,
        SFarBgGridS::at(grid as usize).bg_id_b() as u32,
        SFarBgGridS::at(grid as usize).bg_id_c() as u32,
    );
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_4e0(class);
    if class == 0 {
        return 0;
    }
    let other = da_far_bg_get_other_bg_data_p(object);
    let second = platform::call4(
        W94_FUN_80116930,
        object as u32,
        SFarBgGridS::at(other as usize).bg_id_a() as u32,
        SFarBgGridS::at(other as usize).bg_id_b() as u32,
        SFarBgGridS::at(other as usize).bg_id_c() as u32,
    );
    if second == 0 {
        if crate::game::layouts::DaFarBG::at(object as usize).unk_4e4() == 0 {
            crate::game::layouts::DaFarBG::at(object as usize).set_unk_3c0(0);
        } else {
            crate::game::layouts::DaFarBG::at(object as usize).set_unk_3bc(0);
        }
    }
    let grid = da_far_bg_get_my_bg_data_p(object) as usize;
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_480(signed_to_double(SFarBgGridS::at(grid as usize).width_cells() as i32, W89_R2_5C08_BIAS) as f32);
    let grid = da_far_bg_get_my_bg_data_p(object) as usize;
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_484(signed_to_double(SFarBgGridS::at(grid as usize).height_cells() as i32, W89_R2_5C08_BIAS) as f32);
    let event = platform::call2(W94_FUN_80162D50, 0xD3, 0) as usize;
    if event == 0 {
        crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f0(2);
        crate::game::layouts::DaFarBG::at(object as usize).set_unk_5ec(f32::from_bits(platform::read_u32(W89_R2_5C1C_ZERO)));
    } else {
        crate::game::layouts::DaFarBG::at(object as usize).set_unk_5ec(f32::from_bits(FBaseStageFieldsS::at(event).unk_ac()));
        let variant = FBase::at(event as usize).params() & 0xF;
        if variant == 0 {
            crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f0(0);
        } else if variant == 1 {
            crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f0(1);
        } else if variant == 2 {
            crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f0(2);
        }
    }
    if crate::platform::in_frame(0x8011_9060, || da_far_bg_check_resource(object)) == 0 {
        return 0;
    }
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_x(f32::from_bits(platform::read_u32(W89_R2_5C20_ONE)));
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_y(f32::from_bits(platform::read_u32(W89_R2_5C20_ONE)));
    crate::game::layouts::DBaseActor::at(object as usize).scale().set_z(f32::from_bits(platform::read_u32(W89_R2_5C20_ONE)));
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_4e8(f32::from_bits(platform::read_u32(W89_R2_5C1C_ZERO)));
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_4ec(platform::read_u32(W89_R2_5C1C_ZERO));
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_4f0(platform::read_u32(W89_R2_5C1C_ZERO));
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_62c(0);
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f4(0xFFFF);
    crate::game::layouts::DaFarBG::at(object as usize).set_unk_5f6(0xFFFF);
    for index in 0..100usize {
        let value = platform::call1(W94_FUN_801613A0, 0x1_0000) as u16;
        crate::game::layouts::RecDaFarBgInitializeObject::at(object as usize).set_unk_658(index, value);
    }
    1
}

/// Allocates the `0x8C50`-byte tile-record array and fills every slot.
///
/// Creates the array through `0x802B9250`/`0x802DC7E0` with the
/// `0x80117C10` release hook, stores it at `+0x3B8`, then fills 34 by 22
/// records of `0x30` bytes: each record has three zero/limit triples separated
/// by a `9` marker. The height limit is `-7000.0f` for variant `0` and
/// `-8000.0f` for variant `1`.
///
/// # Original
/// - Ghidra: `FUN_80117AC0` at `0x80117AC0` (312 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80117ac0_FUN_80117ac0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates `0x8C50` bytes, writes `+0x3B8`, fills the array, then calls
/// [`da_far_bg_calc_model_base_pos`].
///
/// # Safety
/// `object` must be live and the allocator must succeed before the fill runs.
///
/// # Confidence
/// high - the allocation, the two constants and the two nested loops are
/// literal.
pub unsafe fn da_far_bg_init_bg_data(object: usize) {
    let far_bg = DaFarBG::at(object);
    let raw = platform::call1(FUN_802B9250, 0x8C50);
    let base = platform::call5(
        W94_FUN_802DC7E0,
        raw,
        W94_CODE_80117C00 as u32,
        W94_FUN_80117C10 as u32,
        0x10,
        0x8C4,
    ) as usize;
    far_bg.set_unk_3b8(base as u32);
    let zero = platform::read_u32(W89_R2_5C1C_ZERO);
    let high = platform::read_u32(W94_R2_5BFC_NEG7000);
    let low = platform::read_u32(W94_R2_5BF8_NEG8000);
    let variant = far_bg.unk_4e4();
    let mut record = base;
    for _ in 0..0x22 {
        for _ in 0..0x16 {
            if variant == 0 {
                SFarBgCellGroupS::at(record).set_unk_0(zero);
                SFarBgCellGroupS::at(record as usize).set_value_b(zero);
                SFarBgCellGroupS::at(record as usize).set_height_limit(high);
            } else if variant == 1 {
                SFarBgCellGroupS::at(record).set_unk_0(zero);
                SFarBgCellGroupS::at(record as usize).set_value_b(zero);
                SFarBgCellGroupS::at(record as usize).set_height_limit(low);
            }
            SFarBgCellGroupS::at(record as usize).set_marker(9);
            if variant == 0 {
                SFarBgCellGroupS::at(record as usize).set_unk_10(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_14(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_18(high);
            } else if variant == 1 {
                SFarBgCellGroupS::at(record as usize).set_unk_10(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_14(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_18(low);
            }
            SFarBgCellGroupS::at(record as usize).set_unk_1c(9);
            if variant == 0 {
                SFarBgCellGroupS::at(record as usize).set_unk_20(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_24(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_28(high);
            } else if variant == 1 {
                SFarBgCellGroupS::at(record as usize).set_unk_20(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_24(zero);
                SFarBgCellGroupS::at(record as usize).set_unk_28(low);
            }
            SFarBgCellGroupS::at(record as usize).set_unk_2c(9);
            record += 0x30;
        }
    }
    crate::platform::in_frame(0x8011_A1E0, || da_far_bg_calc_model_base_pos(object));
}

/// Sets one bit per letter `A..F` for the background model's nodes whose names
/// start with `Scroll`.
///
/// Walks every child of the layout archive, resolves its name through
/// `0x802DF098` and, for the single-letter names `A..F`, sets the matching bit
/// in two byte fields.
///
/// # Original
/// - Ghidra: `FUN_80117C50` at `0x80117C50` (368 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80117c50_FUN_80117c50.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3`/`r4` are the record and
///   index the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - first record (incoming `r3`), carrying the `+0x5EB` byte field.
/// * `index` - second word (incoming `r4`), added to `owner` for `+0x5E8`.
/// * `archive` - layout archive whose children carry the `A..F` names.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x8023B360`, `0x8023B2A0`, `0x802DF098` and writes the bit fields at
/// `owner + index + 0x5E8` and `owner + 0x5EB`.
///
/// # Safety
/// The two records must be live and `archive` must be a live layout archive.
///
/// # Confidence
/// medium - the loop, names and masks are literal; the `owner + index` sum is
/// emitted literally as `add r31,r3,r4`.
pub unsafe fn da_far_bg_set_scroll_flag(owner: u32, index: u32, archive: usize) {
    let far_bg = DaFarBG::at(owner as usize);
    let owner = owner as usize;
    let index = index as usize;
    let combined = owner.wrapping_add(index);
    for child in 0..u32::MAX {
        if child >= platform::call1(W94_FUN_8023B360, archive as u32) {
            break;
        }
        let node = platform::call2(W94_FUN_8023B2A0, archive as u32, child) as usize;
        let name = if SResDictNodeS::at(node as usize).name_offset() == 0 {
            0
        } else {
            (node as u32).wrapping_add(SResDictNodeS::at(node).name_offset() as u32) as usize
        };
        if platform::call3(W94_FUN_802DF098, name as u32, W94_SDA_636C as u32, 6) != 0 {
            continue;
        }
        let letter = crate::game::layouts::RecDaFarBgSetScrollFlagName::at(name as usize).unk_6();
        let bit = match letter {
            b'A' => 1u8,
            b'B' => 2,
            b'C' => 4,
            b'D' => 8,
            b'E' => 0x10,
            b'F' => 0x20,
            _ => continue,
        };
        DaFarBG::at(combined as usize).set_unk_5e8(DaFarBG::at(combined as usize).unk_5e8() | bit);
        far_bg.set_unk_5eb(far_bg.unk_5eb() | bit);
    }
}

/// Recomputes the `+0x48C`/`+0x490` tile scale from a six-float record.
///
/// Reads a six-float extent record through `0x80164B20`/`0x80254110`, divides
/// the `1.0f` reference by its first and sixth entries, then eases `+0xDC` and
/// `+0xE0` toward `1.0f` with the [`da_far_bg_get_zoom_magnif`] interpolation factor.
///
/// # Original
/// - Ghidra: `FUN_801183B0` at `0x801183B0` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801183b0_FUN_801183b0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x48C`, `+0x490`, `+0xDC` and `+0xE0`; calls `0x8011A1A0`.
///
/// # Safety
/// `object` must be live and the extent record must be readable.
///
/// # Confidence
/// medium - the arithmetic is literal; the six-float record comes from
/// `0x80254110`, whose prototype is inferred from the stack layout.
pub unsafe fn da_far_bg_calc_scale(object: usize) {
    let far_bg = DaFarBG::at(object);
    let base_actor = DBaseActor::at(object);
    let mut source = crate::platform::GuestLocal::new( [0u32; 2]);
    source[0] = platform::call1(W94_FUN_80164B20, 0);
    let mut extents = crate::platform::GuestLocal::new( [0f32; 6]);
    platform::call2(
        W94_FUN_80254110,
        source.as_ptr() as u32,
        extents.as_mut_ptr() as u32,
    );
    let one = read_f32(W89_R2_5C20_ONE);
    far_bg.set_unk_48c(read_f32(W94_R2_5BF4_INV204) * (one / extents[0]));
    far_bg.set_unk_490(read_f32(W94_R2_5BF0_INV112) * (one / extents[5]));
    let factor = crate::platform::in_frame(0x8011_A1A0, || da_far_bg_get_zoom_magnif(object));
    let x = far_bg.unk_48c();
    base_actor.scale().set_x(x - ((x - one) as f64 * factor) as f32);
    let y = far_bg.unk_490();
    base_actor.scale().set_y(y - ((y - one) as f64 * factor) as f32);
}

/// Hides the model nodes that lie outside the view box.
///
/// For every child handle of the `0x80168400` list, compares the two
/// three-float spans at `+0x44` and `+0x50`; when they differ, builds a
/// `0x30`-byte record through `0x80238750` and marks the child present or
/// absent with `0x8000D660`.
///
/// # Original
/// - Ghidra: `FUN_80118860` at `0x80118860` (376 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118860_FUN_80118860.c`
/// - Removed: the `0x802DCD6C`/`0x802DCDB8` prologue and epilogue pair
///   (`_savegpr_25`/`_restgpr_25`); the incoming `r3` is the owner and `r4` the
///   object the export printed as that helper's "return".
///
/// # Arguments
/// * `owner` - record whose `+0x4F4` is passed to `0x8016E3A0` (incoming `r3`).
/// * `object` - child list object (incoming `r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80168400`, `0x8023B360`, `0x8023B300`, a `+0x08` vtable slot on the
/// `+0x04` child, `0x80238750`, `0x8016E3A0` and `0x8000D660`.
///
/// # Safety
/// Both records must be live and every child handle must be usable.
///
/// # Confidence
/// medium - the comparison, masks, calls and register roles are literal; the
/// `+0xEC` table and `+0x10` index of the child are inferred from their use as
/// an address and an entry stride.
pub unsafe fn da_far_bg_set_culling_info(owner: usize, object: usize) {
    let mut key = crate::platform::GuestLocal::new( [0u32; 1]);
    key[0] = platform::call1(W94_FUN_80168400, object as u32);
    let count = platform::call1(W94_FUN_8023B360, key.as_ptr() as u32);
    for index in 0..count {
        let item = platform::call2(W94_FUN_8023B300, key.as_ptr() as u32, index) as usize;
        let mut spans = crate::platform::GuestLocal::new( [0f32; 6]);
        for (slot, word) in spans.iter_mut().enumerate() {
            *word = crate::game::layouts::RecDaFarBgSetCullingInfoItem::at(item as usize).span_min_x(slot);
        }
        if spans[0] == spans[3] && spans[1] == spans[4] && spans[2] == spans[5] {
            continue;
        }
        let mut node = FBase::at(object).params() as usize;
        let mut accepted = false;
        if node != 0 {
            let mut filter = crate::platform::GuestLocal::new( [W94_DATA_802F8FF0 as u32]);
            if vcall1(node, 8, filter.as_mut_ptr() as u32) != 0 {
                accepted = true;
            }
        }
        if !accepted {
            node = 0;
        }
        let offset = if item == 0 {
            0
        } else {
            SResDictNodeS::at(item as usize).index() as usize
        };
        let destination = (SFarBgParamNodeS::at(node as usize).unk_ec() as usize).wrapping_add(offset * 0x30);
        let mut scratch = crate::platform::GuestLocal::new( [0u8; 56]);
        platform::call3(
            W94_FUN_80238750,
            scratch.as_mut_ptr() as u32,
            spans.as_ptr() as u32,
            destination as u32,
        );
        let found = platform::call2(
            W94_FUN_8016E3A0,
            (owner + 0x4F4) as u32,
            scratch.as_ptr() as u32,
        );
        platform::call3(
            W94_FUN_8000D660,
            object as u32,
            index,
            (found != 0) as u32,
        );
    }
}

/// Subtracts one indexed tile position from another.
///
/// Writes `base + 0x498/0x49C/0x4A0` minus the same triple at
/// `base + index * 0xC`, in `x/y/z` order.
///
/// # Original
/// - Ghidra: `FUN_801189E0` at `0x801189E0` (60 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801189e0_FUN_801189e0.c`
///
/// # Arguments
/// * `out` - receives the three differences.
/// * `base` - record base.
/// * `index` - entry index; entries are `0xC` bytes apart.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three floats.
///
/// # Safety
/// Both source records and `out..out+0xC` must be readable/writable.
///
/// # Confidence
/// high - the three loads, three stores and the `0xC` stride are literal.
pub unsafe fn da_far_bg_get_scroll_diff(out: usize, base: usize, index: i32) {
    let m_vec3 = MVec3::at(out);
    let far_bg = DaFarBG::at(base);
    let other = base + index as usize * 0xC;
    m_vec3.set_x(far_bg.unk_498() - DaFarBG::at(other as usize).unk_498());
    m_vec3.set_y(far_bg.unk_49c() - DaFarBG::at(other as usize).unk_49c());
    m_vec3.set_z(far_bg.unk_4a0() - DaFarBG::at(other as usize).unk_4a0());
}

/// Loads the three course layout strings and reports whether all succeeded.
///
/// Fetches the grid record through `0x80118D80`, asks `0x80116340` to build the
/// `0x20`/`0x24`/`0x2E` layout, model and archive names, and returns `1` only
/// when every non-zero id produced a name.
///
/// # Original
/// - Ghidra: `FUN_80119060` at `0x80119060` (216 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80119060_FUN_80119060.c`
/// - Removed: the `0x802DCD74`/`0x802DCDC0` prologue and epilogue pair
///   (`_savegpr_27`/`_restgpr_27`); the incoming `r3` is the background object
///   the export printed as that helper's "return", and `r3` is set explicitly
///   to `ok` before the epilogue `bl` at `+0xC4`.
///
/// # Arguments
/// * `object` - background object, the incoming `r3`.
///
/// # Returns
/// `1` when all requested names were built, otherwise `0`.
///
/// # Side effects
/// Calls `0x80118D80` and `0x80116340` three times; fills five `64`-byte stack
/// buffers.
///
/// # Safety
/// `object` must be a live background object.
///
/// # Confidence
/// medium - the ladder and buffers are literal; the export prints the return
/// type as `void` and drops the `0x80118D80` argument, but its callers read the
/// result and `r3` is explicitly published before the epilogue.
pub unsafe fn da_far_bg_check_resource(object: usize) -> u32 {
    let grid = da_far_bg_get_my_bg_data_p(object) as usize;
    let mut layout_a = crate::platform::GuestLocal::new( [0u8; 64]);
    let mut layout_b = crate::platform::GuestLocal::new( [0u8; 64]);
    let mut layout_c = crate::platform::GuestLocal::new( [0u8; 64]);
    let mut model = crate::platform::GuestLocal::new( [0u8; 64]);
    let mut archive = crate::platform::GuestLocal::new( [0u8; 88]);
    let a = platform::call5(
        W94_FUN_80116340,
        object as u32,
        SFarBgGridS::at(grid as usize).bg_id_a() as u32,
        layout_a.as_mut_ptr() as u32,
        model.as_mut_ptr() as u32,
        archive.as_mut_ptr() as u32,
    );
    let b = platform::call5(
        W94_FUN_80116340,
        object as u32,
        SFarBgGridS::at(grid as usize).bg_id_b() as u32,
        layout_b.as_mut_ptr() as u32,
        model.as_mut_ptr() as u32,
        archive.as_mut_ptr() as u32,
    );
    let c = platform::call5(
        W94_FUN_80116340,
        object as u32,
        SFarBgGridS::at(grid as usize).bg_id_c() as u32,
        layout_c.as_mut_ptr() as u32,
        model.as_mut_ptr() as u32,
        archive.as_mut_ptr() as u32,
    );
    let mut ok = 1u32;
    if SFarBgGridS::at(grid as usize).bg_id_a() != 0 && a == 0 {
        ok = 0;
    }
    if SFarBgGridS::at(grid as usize).bg_id_b() != 0 && b == 0 {
        ok = 0;
    }
    if SFarBgGridS::at(grid as usize).bg_id_c() != 0 && c == 0 {
        ok = 0;
    }
    ok
}

/// Projects the scene's half-extents into two output floats.
///
/// Reads the scene pointer at `r13 - 0x5880`, then stores
/// `+0x38 + +0x40 * 0.5f` and `+0x3C - +0x44 * 0.5f`.
///
/// # Original
/// - Ghidra: `FUN_80119140` at `0x80119140` (52 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80119140_FUN_80119140.c`
///
/// # Arguments
/// * `out` - receives two floats.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two floats.
///
/// # Safety
/// `out` must be writable and `r13 - 0x5880` must hold the live scene.
///
/// # Confidence
/// high - the scene pointer, the `0.5f` constant and the two formulas are
/// literal.
pub unsafe fn da_far_bg_get_screen_center_pos(out: usize) {
    let m_vec2 = MVec2::at(out);
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let half = read_f32(W89_R2_5C10_HALF);
    m_vec2.set_x(DBg::at(scene as usize).unk_38() + DBg::at(scene as usize).unk_40() * half);
    m_vec2.set_y(DBg::at(scene as usize).unk_3c() - DBg::at(scene as usize).unk_44() * half);
}

/// Chooses between the `0x80101950` position and the scene-floor fallback.
///
/// Evaluates [`da_far_bg_get_zoom_magnif`] for `param`; when its absolute value exceeds float
/// epsilon the helper copies the three words at `0x80101950(0) + 0x378` to the
/// output, otherwise it copies the scene floor `+0x38` and `+0x3C - 0x44`.
///
/// # Original
/// - Ghidra: `FUN_8011A100` at `0x8011A100` (160 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011a100_FUN_8011a100.c`
///
/// # Arguments
/// * `out` - receives three position words.
/// * `param` - selector forwarded to [`da_far_bg_get_zoom_magnif`].
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes three words and may call `0x80101950(0)`.
///
/// # Safety
/// `out` must be writable, the scene pointer must be live, and `0x80101950`
/// must return a readable object.
///
/// # Confidence
/// medium - the branch and stores are literal; the `0x80101950` argument is
/// taken from the export and its role is unknown.
pub unsafe fn da_far_bg_get_camera_pos(out: usize, param: u32) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let value = crate::platform::in_frame(0x8011_A1A0, || da_far_bg_get_zoom_magnif(param as usize));
    if read_f32(W94_R2_5BE8_EPS) < value.abs() as f32 {
        let object = platform::call1(W94_FUN_80101950, 0) as usize;
        crate::game::layouts::RecDaFarBgGetCameraPosOut::at(out as usize).set_x( crate::game::layouts::RecDaFarBgGetCameraPosObject::at(object as usize).unk_370());
        crate::game::layouts::RecDaFarBgGetCameraPosOut::at(out as usize).set_y( DActor::at(object as usize).unk_37c());
        crate::game::layouts::RecDaFarBgGetCameraPosOut::at(out as usize).set_z( DActor::at(object as usize).unk_380());
    } else {
        crate::game::layouts::RecDaFarBgGetCameraPosOut::at(out as usize).set_x( crate::game::layouts::RecDaFarBgGetCameraPosScene::at(scene as usize).unk_38());
        let depth = DBg::at(scene as usize).unk_44();
        let floor = DBg::at(scene as usize).unk_3c();
        crate::game::layouts::RecDaFarBgGetCameraPosOut::at(out as usize).set_z( platform::read_u32(W89_R2_5C1C_ZERO));
        MVec3::at(out).set_y(floor - depth);
    }
}

/// Dispatches the tile-placement step selected by `+0x4E0`.
///
/// Asks `0x80117A10` for the layer counts, then calls the matching
/// `0x80116D20..0x801177B0` placement routine for classes `1..=7`. Class `0`
/// and values above `7` do nothing.
///
/// # Original
/// - Ghidra: `FUN_8011A1E0` at `0x8011A1E0` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/8011a1e0_FUN_8011a1e0.c`
///
/// # Arguments
/// * `object` - course-background object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80117A10` and one placement routine.
///
/// # Safety
/// `object` must be live and the class must match the initialised grid.
///
/// # Confidence
/// high - the seven-way ladder and the two output pointers are literal.
pub unsafe fn da_far_bg_calc_model_base_pos(object: usize) {
    let mut columns = crate::platform::GuestLocal::<u32>::new( 0u32);
    let mut rows = crate::platform::GuestLocal::<u32>::new( 0u32);
    da_far_bg_get_model_num_xy(
        object,
        ((columns.as_mut_ptr() as *mut u32)) as usize,
        ((rows.as_mut_ptr() as *mut u32)) as usize,
    );
    let routine = match DaFarBG::at(object).unk_4e0() {
        1 => W94_FUN_80116D20,
        2 => W94_FUN_80116EF0,
        3 => W94_FUN_801170B0,
        4 => W94_FUN_80117260,
        5 => W94_FUN_80117410,
        6 => W94_FUN_801175D0,
        7 => W94_FUN_801177B0,
        _ => return,
    };
    platform::call3(routine, object as u32, *columns, *rows);
}

/// Calculates how far the far background has scrolled.
///
/// Reads the scene centre into a local pair through `0x80119140`, then derives
/// the X (`local_30`) from the camera/scene height when the game mode is below
/// two, or from the accumulated `+0x4E8` offset in mode two. The Y
/// (`local_2c`) comes from the same centre minus the `0x80116B10` lift and a
/// half-width offset chosen by the `0x80116BB0` side. Three records of two
/// quads each are then written: X scaled by `+0xDC`, Y by `+0xE0`, and in mode
/// two each X is folded back inside `720 + 100`.
///
/// # Original
/// - Ghidra: `FUN_80118450` at `0x80118450` (768 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118450_FUN_80118450.c`
///
/// # Arguments
/// * `this` - course-background controller.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// 18 float writes across the six quads, plus the `+0x4E8` accumulation.
///
/// # Safety
/// `this` must be live and the camera/scene globals must hold live objects.
///
/// # Confidence
/// medium - every branch, scale and store is literal; the quad role and the
/// `+0x438..+0x448` weights are inferred from their use as per-quad scale.
pub unsafe fn da_far_bg_calc_scroll_bg(this: usize) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let camera = platform::read_u32(SDA_58B0_OBJECT) as usize;
    let mut centre = crate::platform::GuestLocal::new( [0f32; 2]);
    da_far_bg_get_screen_center_pos(centre.as_mut_ptr() as usize);
    let mut x = read_f32(INIT_WORD_80377DC8);
    let mut y = crate::game::layouts::GlbInitWordAt80377dc8::at(INIT_WORD_80377DC8 as usize).unk_4();
    let _tail = crate::game::layouts::GlbInitWordAt80377dc8::at(INIT_WORD_80377DC8 as usize).unk_8();
    let mode = platform::read_u32(W100_SDA_5478_MODE);
    if mode < 2 {
        if read_f32(W100_R2_5BE8_EPS) < crate::game::layouts::DaFarBG::at(this as usize).unk_5ec().abs() {
            x = centre[0] - crate::game::layouts::DaFarBG::at(this as usize).unk_5ec();
        } else {
            x = centre[0] - DBg::at(camera as usize).area_left();
        }
    } else if mode == 2 {
        let spacing = DBg::at(camera as usize).max_screen_width() as f64;
        let mut offset =
            (DBg::at(scene as usize).unk_38() - crate::game::layouts::RecDaFarBgCalcScrollBgCamera::at(camera as usize).unk_8fea8()) as f64;
        let tolerance =
            (read_f32(W100_R2_5BEC_0_9) as f64 * -spacing) as f32 as f64;
        if tolerance <= offset {
            if (read_f32(W100_R2_5BEC_0_9) as f64 * spacing) < offset {
                offset = (offset - spacing) as f32 as f64;
            }
        } else {
            offset = (offset + spacing) as f32 as f64;
        }
        if platform::call1(W100_FUN_800B3B50, 0xFFFF_FFFF) == 0
            && (platform::read_u8(W100_SDA_5986_INPUT) & 0xF) == 0
        {
            crate::game::layouts::DaFarBG::at(this as usize).set_unk_4e8(crate::game::layouts::DaFarBG::at(this as usize).unk_4e8() + offset as f32);
        }
        x = crate::game::layouts::DaFarBG::at(this as usize).unk_4e8();
    }
    match da_far_bg_get_scroll_base_type(this) {
        0 => {
            let half = DBg::at(scene as usize).unk_44() * read_f32(W100_R2_5C10_HALF);
            y = ((centre[1] - half) as f64 - da_far_bg_get_scroll_base_y(this)) as f32;
        }
        1 => {
            let half = DBg::at(scene as usize).unk_44() * read_f32(W100_R2_5C10_HALF);
            y = ((centre[1] + half) as f64 - da_far_bg_get_scroll_base_y(this)) as f32;
        }
        2 => {
            y = (centre[1] as f64 - da_far_bg_get_scroll_base_y(this)) as f32;
        }
        _ => {}
    }
    let zero = read_f32(W100_R2_5C1C_ZERO);
    let limit = read_f32(W100_R2_5BE4_HUNDRED);
    let mut quad = 0;
    while quad < 3 {
        let record = this + quad * 0x18;
        SFarBgQuadS::at(record as usize).set_unk_498(x * crate::game::layouts::DBaseActor::at(this as usize).scale().x() * SFarBgQuadS::at(record as usize).weight_x());
        SFarBgQuadS::at(record as usize).set_unk_49c(y * crate::game::layouts::DBaseActor::at(this as usize).scale().y() * SFarBgQuadS::at(record as usize).weight_y());
        SFarBgQuadS::at(record as usize).set_unk_4a0(zero);
        if mode == 2 {
            while limit + read_f32(W89_SDA_5388_WIDTH) < SFarBgQuadS::at(record as usize).unk_498().abs() {
                let value = SFarBgQuadS::at(record as usize).unk_498();
                let step = read_f32(W89_SDA_5388_WIDTH);
                SFarBgQuadS::at(record as usize).set_unk_498(if value <= zero { value + step } else { value - step });
            }
        }
        SFarBgQuadS::at(record as usize).set_unk_4a4(x * crate::game::layouts::DBaseActor::at(this as usize).scale().x() * SFarBgQuadS::at(record as usize).weight2_x());
        SFarBgQuadS::at(record as usize).set_unk_4a8(y * crate::game::layouts::DBaseActor::at(this as usize).scale().y() * SFarBgQuadS::at(record as usize).weight2_y());
        SFarBgQuadS::at(record as usize).set_unk_4ac(zero);
        if mode == 2 {
            while limit + read_f32(W89_SDA_5388_WIDTH) < SFarBgQuadS::at(record as usize).unk_4a4().abs() {
                let value = SFarBgQuadS::at(record as usize).unk_4a4();
                let step = read_f32(W89_SDA_5388_WIDTH);
                SFarBgQuadS::at(record as usize).set_unk_4a4(if value <= zero { value + step } else { value - step });
            }
        }
        quad += 1;
    }
}

/// Advances every tile animation of the background actor by one frame.
///
/// Runs only while the game is not paused, the low input nibble is clear and
/// the `0x80375460` variant byte is zero. For each of the 3 x 9 records at
/// `+0x3C4`, the first clip is advanced against its parent collider and, when
/// `+0x62C` is set, the second clip is time-scaled from `+0x634` and clamped to
/// `0x80167B80`'s end time. Two `+0x14` virtuals close each record, then the
/// `+0x430` record gets the same treatment.
///
/// # Original
/// - Ghidra: `FUN_80118DC0` at `0x80118DC0` (664 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118dc0_FUN_80118dc0.c`
///
/// # Arguments
/// * `this` - course-background controller owning the tile records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Advances animation frame counters (`+0x638`) and issues several virtual
/// calls; no direct field writes outside the animation objects.
///
/// # Safety
/// The collider global must be live and every non-null `+0x3C4` record must
/// expose its vtable at offset `0`.
///
/// # Confidence
/// medium - the loop bounds and time clamps are literal; `0x80167B80` is
/// declared `double` and its result is used as a frame limit.
pub unsafe fn da_far_bg_update_anim(this: usize) {
    if platform::call1(W100_FUN_800B3B50, 0xFFFF_FFFF) != 0
        || (platform::read_u8(W100_SDA_5986_INPUT) & 0xF) != 0
    {
        return;
    }
    let collider = platform::read_u32(SDA_5940_OBJECT) as usize;
    let parent = SSceneColliderS::at(collider as usize).armed() as usize;
    let reset = crate::game::layouts::DaFarBG::at(this as usize).unk_62d() != 0;
    if reset {
        crate::game::layouts::DaFarBG::at(this as usize).set_unk_62d(0);
    }
    let variant = crate::game::layouts::DaFarBG::at(this as usize).unk_4e4() as usize;
    if crate::game::layouts::GlbW100DataAt80375460::at(W100_DATA_80375460 as usize).unk_0(variant) == 0 {
        let zero = read_f32(W100_R2_5C1C_ZERO);
        let mut group = 0;
        while group < 3 {
            let mut slot = 0;
            while slot < 9 {
                let record = crate::game::layouts::RecDaFarBgUpdateAnimThis::at(this as usize).unk_3c4(group).unk_3c4(slot) as usize;
                // observed 0x80118E64..0x80118E70: `lwz r3,0x3C4(r27)` then
                // `lwz r0,0x0(r3)` / `cmpi 0` / `bc 12,2` - the block runs on
                // `record->first != 0`; there is no null test on the record.
                let first = DaFarBGCMdlDataT::at(record).unk_0() as usize;
                if first != 0 {
                    if parent != 0 && DaFarBGCMdlDataT::at(record as usize).effect() != 0 {
                        call_f64_u32(W100_FUN_80168FE0, zero as f64, DaFarBGCMdlDataT::at(record as usize).effect());
                        call_f64_u32(
                            FUN_801680E0,
                            read_f32(W100_R2_5C20_ONE) as f64,
                            DaFarBGCMdlDataT::at(record as usize).effect(),
                        );
                    }
                    if crate::game::layouts::DaFarBG::at(this as usize).unk_62c() != 0 {
                        let clip = DaFarBGCMdlDataT::at(record as usize).extra() as usize;
                        if clip != 0 {
                            if reset {
                                crate::game::layouts::DaFarBG::at(this as usize).set_unk_638(f32::from_bits(crate::game::layouts::DaFarBG::at(this as usize).unk_630()));
                            }
                            let speed = crate::game::layouts::DaFarBG::at(this as usize).unk_634();
                            let mut time = crate::game::layouts::DaFarBG::at(this as usize).unk_638();
                            if (speed as f64) < zero as f64 {
                                let next = time + speed;
                                if (next as f64) < zero as f64 {
                                    time = zero;
                                } else {
                                    time = next;
                                }
                            } else {
                                let end = {
                                    let f = crate::platform::guest_fn!(W100_FUN_80167B80, fn(usize, u32) -> f64);
                                    f(clip, 0)
                                };
                                let next = time + speed;
                                if (next as f64) < end {
                                    time = next;
                                } else {
                                    let end = {
                                        let f = crate::platform::guest_fn!(W100_FUN_80167B80, fn(usize, u32) -> f64);
                                        f(clip, 0)
                                    };
                                    time = end as f32;
                                }
                            }
                            crate::game::layouts::DaFarBG::at(this as usize).set_unk_638(time);
                            call_f64_u32_u32(
                                W100_FUN_80167B20,
                                time as f64,
                                clip as u32,
                                0,
                            );
                        }
                    }
                    vcall0(first, 0x1C);
                }
                if crate::game::layouts::DaFarBG::at(this as usize).unk_62c() == 0 {
                    let extra = DaFarBGCMdlDataT::at(record as usize).extra() as usize;
                    if extra != 0 {
                        vcall0(extra, 0x14);
                    }
                }
                let second = DaFarBGCMdlDataT::at(record as usize).second() as usize;
                if second != 0 {
                    vcall0(second, 0x14);
                }
                slot += 1;
            }
            group += 1;
        }
    }
    let owner = crate::game::layouts::DaFarBG::at(this as usize).unk_430() as usize;
    if owner != 0 {
        let head = DaFarBGCMdlDataT::at(owner).unk_0() as usize;
        if head != 0 {
            vcall0(head, 0x1C);
        }
        let extra = DaFarBGCMdlDataT::at(owner as usize).extra() as usize;
        if extra != 0 {
            vcall0(extra, 0x14);
        }
        let second = DaFarBGCMdlDataT::at(owner as usize).second() as usize;
        if second != 0 {
            vcall0(second, 0x14);
        }
    }
}

/// Builds the view box of the far background from the camera and the picture size.
///
/// The quad's four corners are `(-0.5 * scene[+0x40], +0.5 * -scene[+0x40],
/// +0.5 * scene[+0x44], -0.5 * scene[+0x44])` with scale `1.0` and far plane
/// `20000.0`. A `0x80164B20(0.5, scene[+0x44], 0)` handle and a 60-byte
/// matrix buffer built by `0x802540B0` are passed to the six-double emitter.
///
/// # Original
/// - Ghidra: `FUN_80118760` at `0x80118760` (244 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80118760_FUN_80118760.c`
///
/// # Arguments
/// - `this`: balloon actor; `+0x4F4` receives the emitter output.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Calls `0x80164B20`, `0x802540B0` and `0x8016DEC0`; writes the `+0x4F4`
/// record through the emitter.
///
/// # Safety
/// `this` and the `r13 - 0x5880` scene must be live.
///
/// # Confidence
/// medium - the two half extents, the constants and the buffer are literal; the
/// export prints the six emitter operands in a different order from the raw
/// `fmr` sequence, so this body follows the instruction order
/// `(f31, f30, f29, f28, f27, f26)` with `f31 = 0.5 * -scene[+0x40]`.
pub unsafe fn da_far_bg_init_frustum(this: usize) {
    let half = read_f32(W89_R2_5C10_HALF);
    let one = read_f32(W89_R2_5C20_ONE);
    let far = read_f32(W100_R2_5BE0_20000);
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let depth = DBg::at(scene as usize).unk_44();
    let inner = half * -DBg::at(scene as usize).unk_40();
    let outer = half * depth;
    let mut handle = crate::platform::GuestLocal::new( call_f64_f64_u32_ret(
        W94_FUN_80164B20,
        half as f64,
        depth as f64,
        0,
    ));
    let mut scratch = crate::platform::GuestLocal::new( [0u32; 15]);
    platform::call2(
        W106_FUN_802540B0,
        ((handle.as_mut_ptr() as *mut u32)) as u32,
        scratch.as_mut_ptr() as u32,
    );
    w106_call_f64x6_u32_u32_u32(
        W106_FUN_8016DEC0,
        outer as f64,
        (-outer) as f64,
        inner as f64,
        (-inner) as f64,
        one as f64,
        far as f64,
        (this + DaFarBG::OFFSET_UNK_4F4) as u32,
        scratch.as_mut_ptr() as u32,
        1,
    );
}

/// Builds one grid cell's model, layout and quad records.
///
/// The function first formats the course background names with
/// `0x80116340(controller, variant, ...)`, resolves the archive name with
/// `0x80239E30`, optionally binds the two per-course words from
/// `0x80375474`/`0x80375478` (through `0x8000F0F0`), then allocates a `0x40`
/// byte model holder, binds it with `0x80169D90`, and walks the model's entry
/// list looking for a name that does not start with `"Trans_"` (compared by
/// `0x802DF098`), which sets the `+0x10` flag on the record.
///
/// The main body then allocates a `0x38` byte effect model, binds and commits
/// it (`0x801650D0`), and when the model's `+0x24` word is zero writes the
/// `Effect0_d` index matches into the controller's `+0x5F4` short array. When
/// `extra` is non-zero it also builds the two `0x2C` byte layout records
/// (`0x80167420` / `0x80165C30`) and applies the `+0x62C` color branch. Finally
/// it selects the `0x15`/`0x13` or `0xF`/`0xE` animation, and binds `+0xDC`,
/// `+0x394` to the main record.
///
/// # Original
/// - Ghidra: `FUN_80116430` at `0x80116430` (1,280 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80116430_FUN_80116430.c`
///
/// # Arguments
/// - `controller`: course-background controller; `+0x4E4` selects the mode and
///   `+0x39C`/`+0x3`/`+0x62C`/`+0xDC`/`+0x394` are used.
/// - `variant`: halfword forwarded to `0x80116340` (its second argument).
/// - `records`: 0x240-byte tile record; receives the four child pointers, the
///   `+0x10`/`+0x11` flags and the `+0x34` byte of the effect model.
/// - `extra`: non-zero to build the two extra layout records.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates four child objects, binds them, fills the controller's `+0x5F4`
/// short list and writes `+0x5F4..+0x5FA` through the model entry count.
///
/// # Safety
/// `controller` and `records` must be live; the `r13 - 0x5648` loader must hold
/// the course archive and the `r13 - 0x6374` string table must be readable.
///
/// # Confidence
/// medium - every call, offset and constant is literal; `0x80116340` is invoked
/// by address because its archive-handle result is not part of its translated
/// signature, and `0x80169CD0`/`0x80168D10` receive the freshly allocated
/// pointer as their dropped argument.
pub unsafe fn da_far_bg_create_model(
    controller: usize,
    variant: u32,
    records: usize,
    extra: u32,
) {
    let far_bgc_mdl_data_t = DaFarBGCMdlDataT::at(records);
    let mut layout = crate::platform::GuestLocal::new( [0u32; 16]);
    let mut model = crate::platform::GuestLocal::new( [0u32; 16]);
    let mut archive = crate::platform::GuestLocal::new( [0u32; 16]);
    let mut id = crate::platform::GuestLocal::new( platform::call5(
        W94_FUN_80116340,
        controller as u32,
        variant,
        layout.as_mut_ptr() as u32,
        model.as_mut_ptr() as u32,
        archive.as_mut_ptr() as u32,
    ));
    let model_id = platform::call2(
        W94_FUN_80239E30,
        ((id.as_mut_ptr() as *mut u32)) as u32,
        archive.as_mut_ptr() as u32,
    );
    let mut model_list = crate::platform::GuestLocal::new( model_id);
    if platform::call3(W106_FUN_80081BE0, 1, 0x2A, 1) != 0 {
        let index = crate::game::layouts::RecDaFarBgCreateModelController::at(controller as usize).unk_4e4() as usize;
        let mut value = crate::platform::GuestLocal::new( model_id);
        let mut first = crate::platform::GuestLocal::new( crate::game::layouts::GlbW106TblAt80375474::at(W106_TBL_80375474 as usize).unk_0(index));
        platform::call3(
            W106_FUN_8000F0F0,
            ((value.as_mut_ptr() as *mut u32)) as u32,
            1,
            ((first.as_mut_ptr() as *mut u32)) as u32,
        );
        let mut value = crate::platform::GuestLocal::new( model_id);
        let mut second = crate::platform::GuestLocal::new( crate::game::layouts::GlbW106TblAt80375478::at(W106_TBL_80375478 as usize).unk_0(index));
        platform::call3(
            W106_FUN_8000F0F0,
            ((value.as_mut_ptr() as *mut u32)) as u32,
            2,
            ((second.as_mut_ptr() as *mut u32)) as u32,
        );
    }
    let _ = platform::call2(FUN_8023A0B0, ((id.as_mut_ptr() as *mut u32)) as u32, model.as_mut_ptr() as u32);
    let _ = platform::call2(W106_FUN_8023A190, ((id.as_mut_ptr() as *mut u32)) as u32, model.as_mut_ptr() as u32);
    let holder = platform::call1(FUN_802B9210, 0x40) as usize;
    let mut main = 0u32;
    if holder != 0 {
        main = platform::call1(FUN_80169CD0, holder as u32);
    }
    far_bgc_mdl_data_t.set_unk_0(main);
    let mut id_word = crate::platform::GuestLocal::new( model_id);
    platform::call6(
        W94_FUN_80169D90,
        main,
        ((id_word.as_mut_ptr() as *mut u32)) as u32,
        (controller + DaFarBG::OFFSET_UNK_39C) as u32,
        0x60,
        1,
        0,
    );
    // Walk the model's entry list until a non-`Trans_` name is found.
    let mut index = 0usize;
    loop {
        let count = platform::call1(
            W94_FUN_8023B360,
            ((model_list.as_mut_ptr() as *mut u32)) as u32,
        ) as usize;
        if count <= index {
            break;
        }
        let node = platform::call2(
            W94_FUN_8023B2A0,
            ((model_list.as_mut_ptr() as *mut u32)) as u32,
            index as u32,
        ) as usize;
        let node = if SResDictNodeS::at(node as usize).name_offset() == 0 {
            0
        } else {
            node + SResDictNodeS::at(node as usize).name_offset() as usize
        };
        if platform::call3(
            W94_FUN_802DF098,
            node as u32,
            W106_SDA_6374_TRANS as u32,
            6,
        ) == 0
        {
            far_bgc_mdl_data_t.set_flag_10(1);
            break;
        }
        index += 1;
    }
    let cell = platform::call2(FUN_8023A0B0, ((id.as_mut_ptr() as *mut u32)) as u32, archive.as_mut_ptr() as u32);
    if cell != 0 {
        let effect = platform::call1(FUN_802B9210, 0x38) as usize;
        if effect != 0 {
            let _ = platform::call1(FUN_80168D10, effect as u32);
            platform::write_u32(effect, W106_VTABLE_80303408 as u32);
        }
        far_bgc_mdl_data_t.set_effect(effect as u32);
        let mut model_word = crate::platform::GuestLocal::new( model_id);
        let mut cell_word = crate::platform::GuestLocal::new( cell);
        platform::call5(
            W106_FUN_801650D0,
            effect as u32,
            ((model_word.as_mut_ptr() as *mut u32)) as u32,
            ((cell_word.as_mut_ptr() as *mut u32)) as u32,
            (controller + DaFarBG::OFFSET_UNK_39C) as u32,
            0,
        );
        let _ = vcall1(
            far_bgc_mdl_data_t.unk_0() as usize,
            0x18,
            far_bgc_mdl_data_t.effect(),
        );
        if SArchiveCellS::at(cell as usize).unk_24() == 0 {
            let _ = call_f64_u32(
                FUN_801680E0,
                read_f32(W89_R2_5C1C_ZERO) as f64,
                far_bgc_mdl_data_t.effect(),
            );
            SFarBgEffectS::at(far_bgc_mdl_data_t.effect() as usize).set_unk_34(1);
            far_bgc_mdl_data_t.set_flag_11(1);
            let mut cursor = controller;
            let mut matched = 0usize;
            let mut entry = 0usize;
            loop {
                let count = platform::call1(
                    W106_FUN_8023B8C0,
                    ((model_list.as_mut_ptr() as *mut u32)) as u32,
                ) as usize;
                if entry >= count {
                    break;
                }
                let node = platform::call2(
                    W94_FUN_8023B300,
                    ((model_list.as_mut_ptr() as *mut u32)) as u32,
                    entry as u32,
                ) as usize;
                let node = if SResDictNodeS::at(node as usize).name_offset() == 0 {
                    0
                } else {
                    node + SResDictNodeS::at(node as usize).name_offset() as usize
                };
                let mut name = crate::platform::GuestLocal::new( [0u8; 16]);
                platform::call4(
                    FUN_802E16E8,
                    name.as_mut_ptr() as u32,
                    0x10,
                    W106_STR_EFFECT0 as u32,
                    (matched + 1) as u32,
                );
                if platform::call2(
                    W106_FUN_802E1C88,
                    node as u32,
                    name.as_mut_ptr() as u32,
                ) != 0
                {
                    DaFarBG::at(cursor as usize).set_unk_5f4(entry as u16);
                    cursor += 2;
                    matched += 1;
                }
                entry += 1;
            }
        } else {
            let _ = call_f64_u32(
                FUN_801680E0,
                read_f32(W89_R2_5C20_ONE) as f64,
                far_bgc_mdl_data_t.effect(),
            );
            SFarBgEffectS::at(far_bgc_mdl_data_t.effect() as usize).set_unk_34(0);
        }
    }
    if extra != 0 {
        let third = platform::call2(
            W94_FUN_8023A270,
            ((id.as_mut_ptr() as *mut u32)) as u32,
            archive.as_mut_ptr() as u32,
        );
        if third != 0 {
            let object = platform::call1(FUN_802B9210, 0x2C) as usize;
            if object != 0 {
                FBase::at(object).set_id(W106_VTABLE_803295D8 as u32);
                FBase::at(object as usize).set_params(0);
                crate::game::layouts::RecDaFarBgCreateModelObject::at(object as usize).set_profile_name( 0);
                platform::call1(FUN_8016A5E0, (object + FBase::OFFSET_UPDATE_REQUEST) as u32);
                FBase::at(object).set_id(W106_VTABLE_80329578 as u32);
                DaFarBG::at(object as usize).set_unk_28(0);
            }
            far_bgc_mdl_data_t.set_extra(object as u32);
            let mut model_word = crate::platform::GuestLocal::new( model_id);
            let mut third_word = crate::platform::GuestLocal::new( third);
            platform::call7(
                W94_FUN_80167420,
                object as u32,
                ((model_word.as_mut_ptr() as *mut u32)) as u32,
                ((third_word.as_mut_ptr() as *mut u32)) as u32,
                (controller + DaFarBG::OFFSET_UNK_39C) as u32,
                0,
                1,
                0,
            );
            if DaFarBG::at(controller).unk_62c() as i8 == 0 {
                let _ = platform::call3(W89_FUN_80167B60, object as u32, 0, 0);
            } else {
                let zero = read_f32(W89_R2_5C1C_ZERO) as f64;
                w106_call_f64_u32_u32(W106_FUN_80167BA0, zero, object as u32, 0);
                w106_call_f64_u32_u32(W106_FUN_80167B40, zero, object as u32, 0);
                let _ = platform::call3(W89_FUN_80167B60, object as u32, 1, 0);
            }
            let _ = vcall1(
                far_bgc_mdl_data_t.unk_0() as usize,
                0x18,
                far_bgc_mdl_data_t.extra(),
            );
        }
        let second = platform::call2(
            W106_FUN_8023A190,
            ((id.as_mut_ptr() as *mut u32)) as u32,
            archive.as_mut_ptr() as u32,
        );
        if second != 0 {
            let object = platform::call1(FUN_802B9210, 0x2C) as usize;
            if object != 0 {
                FBase::at(object).set_id(W106_VTABLE_803295D8 as u32);
                FBase::at(object as usize).set_params(0);
                crate::game::layouts::RecDaFarBgCreateModelObject::at(object as usize).set_profile_name( 0);
                platform::call1(FUN_8016A5E0, (object + FBase::OFFSET_UPDATE_REQUEST) as u32);
                FBase::at(object).set_id(W106_VTABLE_80329518 as u32);
                DaFarBG::at(object as usize).set_unk_28(0);
            }
            far_bgc_mdl_data_t.set_second(object as u32);
            let mut model_word = crate::platform::GuestLocal::new( model_id);
            let mut second_word = crate::platform::GuestLocal::new( second);
            platform::call6(
                W106_FUN_80165C30,
                object as u32,
                ((model_word.as_mut_ptr() as *mut u32)) as u32,
                ((second_word.as_mut_ptr() as *mut u32)) as u32,
                (controller + DaFarBG::OFFSET_UNK_39C) as u32,
                0,
                1,
            );
            let _ = platform::call3(W106_FUN_80166340, object as u32, 0, 0);
            let _ = vcall1(
                far_bgc_mdl_data_t.unk_0() as usize,
                0x18,
                far_bgc_mdl_data_t.second(),
            );
        }
    }
    // observed 0x801168A0..0x8011690C: `+0x0` is loaded again for every call.
    let head = || far_bgc_mdl_data_t.unk_0();
    if call0_u32(W106_FUN_80089030) == 0 {
        if crate::game::layouts::RecDaFarBgCreateModelController::at(controller as usize).unk_4e4() == 0 {
            let _ = platform::call3(W94_FUN_8016A2A0, head(), 0x15, 1);
        } else {
            let _ = platform::call3(W94_FUN_8016A2A0, head(), 0x13, 0);
        }
    } else if crate::game::layouts::RecDaFarBgCreateModelController::at(controller as usize).unk_4e4() == 0 {
        let _ = platform::call3(W94_FUN_8016A2A0, head(), 0xF, 0xFFFF_FFFF);
    } else {
        let _ = platform::call3(W94_FUN_8016A2A0, head(), 0xE, 0xFFFF_FFFF);
    }
    platform::call2(FUN_8016A150, head(), (controller + DBaseActor::OFFSET_SCALE) as u32);
    platform::call1(W106_FUN_80064BE0, head());
    platform::call2(W106_FUN_8016A000, head(), (controller + DaFarBG::OFFSET_UNK_394) as u32);
}

/// Rebuilds the whole `3 x 9` background grid.
///
/// [`da_far_bg_init_bg_data`] resets the grid, then 27 `0x240`-byte tile records are
/// allocated from `0x802B9210` and built with [`da_far_bg_create_model`]; the row variant
/// halfword comes from `0x80118D80` (`+0xA`, `+0xC`, `+0xE`) and the `+0x5E4`
/// count is bumped once per set bit of `+0x5EB`. The optional tenth tile
/// (`+0x104`, always row `1`) exists only when `0x80081BE0(1,1,1)` is non-zero.
/// The tail seeds the per-row `+0x438`/`+0x43C` and `+0x444`/`+0x448` pairs from
/// `0x80116A70`/`0x80116AC0` and, when `0x80118D80` selects a second grid,
/// divides the difference by the tile count through the signed-to-double bias
/// idiom.
///
/// # Original
/// - Ghidra: `FUN_80117DC0` at `0x80117DC0` (1,512 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80117dc0_FUN_80117dc0.c`
///
/// # Arguments
/// - `controller`: course-background controller; writes `+0x3C4..+0x42C`,
///   `+0x430`, `+0x434`, `+0x5E4` and `+0x438..+0x478`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Allocates up to 28 records, fills 27 grid slots and one optional slot.
///
/// # Safety
/// `controller` must be live and its grid records writable for `0x240` bytes.
///
/// # Confidence
/// medium - the allocation, the 27-record walk, the bit ladder and the two
/// interpolation formulas are literal; the export's initial `GQR0` block only
/// spills unused incoming paired-single registers and is not reproduced.
pub unsafe fn da_far_bg_create_heap(controller: usize) {
    let far_bg = DaFarBG::at(controller);
    crate::platform::in_frame(0x8011_7AC0, || da_far_bg_init_bg_data(controller));
    far_bg.set_unk_5e4(0);
    for row in 0..3usize {
        for column in 0..9usize {
            let record = platform::call1(FUN_802B9210, 0x240) as usize;
            if record != 0 {
                platform::call5(
                    FUN_802DC9A0,
                    (record + DaFarBGCMdlDataT::OFFSET_KAZAN_ENTRIES) as u32,
                    W106_FUN_8009AEC0 as u32,
                    W106_FUN_80046410 as u32,
                    0x114,
                    2,
                );
            }
            crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).unk_3c4(row).set_unk_3c4(column, record as u32);
            let first = (column == 0) as u32;
            DaFarBGCMdlDataT::at(record).set_unk_0(0);
            DaFarBGCMdlDataT::at(record as usize).set_effect(0);
            DaFarBGCMdlDataT::at(record as usize).set_second(0);
            DaFarBGCMdlDataT::at(record as usize).set_extra(0);
            DaFarBGCMdlDataT::at(record as usize).set_flag_10(0);
            DaFarBGCMdlDataT::at(record as usize).set_flag_11(0);
            DaFarBGCMdlDataT::at(record as usize).set_unk_12(0);
            DaFarBGCMdlDataT::at(record as usize).set_unk_13(0);
            DaFarBGCMdlDataT::at(record as usize).set_present(0);
            let grid = da_far_bg_get_my_bg_data_p(controller) as usize;
            let variant = match row {
                0 => SFarBgGridS::at(grid as usize).bg_id_a(),
                1 => SFarBgGridS::at(grid as usize).bg_id_b(),
                2 => SFarBgGridS::at(grid as usize).bg_id_c(),
                _ => 0,
            };
            crate::platform::in_frame(0x8011_6430, || da_far_bg_create_model(controller, variant as u32, record, first));
        }
        let slot = crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).unk_3c4_x24(row) as usize;
        let mut key = crate::platform::GuestLocal::new( platform::call1(W94_FUN_80168400, platform::read_u32(slot)));
        crate::platform::in_frame(0x8011_7C50, || da_far_bg_set_scroll_flag(controller as u32, row as u32, ((key.as_mut_ptr() as *mut u32)) as usize));
    }
    let mode = platform::call3(W106_FUN_80081BE0, 1, 1, 1);
    far_bg.set_unk_434(if mode == 0 { 3 } else { 1 });
    if crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).unk_434() == 3 {
        far_bg.set_unk_430(0);
    } else {
        let record = platform::call1(FUN_802B9210, 0x240) as usize;
        if record != 0 {
            platform::call5(
                FUN_802DC9A0,
                (record + DaFarBGCMdlDataT::OFFSET_KAZAN_ENTRIES) as u32,
                W106_FUN_8009AEC0 as u32,
                W106_FUN_80046410 as u32,
                0x114,
                2,
            );
        }
        far_bg.set_unk_430(record as u32);
        DaFarBGCMdlDataT::at(record).set_unk_0(0);
        DaFarBGCMdlDataT::at(record as usize).set_effect(0);
        DaFarBGCMdlDataT::at(record as usize).set_second(0);
        DaFarBGCMdlDataT::at(record as usize).set_extra(0);
        DaFarBGCMdlDataT::at(record as usize).set_flag_10(0);
        DaFarBGCMdlDataT::at(record as usize).set_flag_11(0);
        DaFarBGCMdlDataT::at(record as usize).set_unk_12(0);
        DaFarBGCMdlDataT::at(record as usize).set_unk_13(0);
        DaFarBGCMdlDataT::at(record as usize).set_present(0);
        crate::platform::in_frame(0x8011_6430, || da_far_bg_create_model(controller, 0x104, record, 1));
    }
    if far_bg.unk_430() != 0 {
        let slot = far_bg.unk_430() as usize;
        let mut key = crate::platform::GuestLocal::new( platform::call1(W94_FUN_80168400, platform::read_u32(slot)));
        crate::platform::in_frame(0x8011_7C50, || da_far_bg_set_scroll_flag(
            controller as u32,
            far_bg.unk_434(),
            ((key.as_mut_ptr() as *mut u32)) as usize,
        ));
    }
    let flags = far_bg.unk_5eb();
    for bit in [1u8, 2, 4, 8, 0x10, 0x20] {
        if flags & bit != 0 {
            let count = crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).unk_5e4();
            far_bg.set_unk_5e4((count + 1) as u32);
        }
    }
    let zero = read_f32(W89_R2_5C1C_ZERO);
    for offset in [DaFarBG::OFFSET_UNK_43C, DaFarBG::OFFSET_UNK_438, DaFarBG::OFFSET_UNK_448, DaFarBG::OFFSET_UNK_444, DaFarBG::OFFSET_UNK_454, DaFarBG::OFFSET_UNK_450, DaFarBG::OFFSET_UNK_460, DaFarBG::OFFSET_UNK_45C, DaFarBG::OFFSET_UNK_46C, DaFarBG::OFFSET_UNK_468, DaFarBG::OFFSET_UNK_478, DaFarBG::OFFSET_UNK_474] {
        crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).set_unk_0(offset, zero);
    }
    let first_a = crate::platform::in_frame(0x8011_6A70, || da_far_bg_get_h_scroll_spd_ratio(controller, 0));
    let first_b = crate::platform::in_frame(0x8011_6AC0, || da_far_bg_get_v_scroll_spd_ratio(controller, 0));
    far_bg.set_unk_438(first_a as f32);
    far_bg.set_unk_43c(first_b as f32);
    if da_far_bg_get_other_bg_data_p(controller) == 0 {
        let mut cursor = controller;
        let count = crate::game::layouts::RecDaFarBgCreateHeapController::at(controller as usize).unk_5e4();
        let mut row = 1;
        while row < count {
            DaFarBG::at(cursor as usize).set_unk_444(first_a as f32);
            DaFarBG::at(cursor as usize).set_unk_448(first_b as f32);
            cursor += 0xC;
            row += 1;
        }
        return;
    }
    let bias = W89_R2_5C08_BIAS;
    let count = far_bg.unk_5e4();
    let delta = signed_to_double(count as i32, bias);
    let second_a = crate::platform::in_frame(0x8011_6A70, || da_far_bg_get_h_scroll_spd_ratio(controller, 1));
    let mut step_a = (((first_a - second_a) as f32) / (delta as f32)).abs() as f64;
    let second_b = crate::platform::in_frame(0x8011_6AC0, || da_far_bg_get_v_scroll_spd_ratio(controller, 1));
    let mut step_b = (((first_b - second_b) as f32) / (delta as f32)).abs();
    if (far_bg.unk_438() - (step_a * (delta as f32 as f64)) as f32) <= 0.0
        || (far_bg.unk_43c() - (step_b * (delta as f32)) as f64 as f32) <= 0.0
    {
        let count = far_bg.unk_5e4();
        let delta = signed_to_double(count as i32, bias);
        let half = read_f32(W89_R2_5C10_HALF);
        step_a = ((half * far_bg.unk_438()) / (delta as f32)) as f64;
        step_b = (half * far_bg.unk_43c()) / (delta as f32);
    }
    let mut used = 0u32;
    let mut cursor = controller;
    for pair in 0..3usize {
        if far_bg.unk_5eb() & (1 << (pair * 2)) as u8 == 0 {
            DaFarBG::at(cursor as usize).set_unk_43c(zero);
            DaFarBG::at(cursor as usize).set_unk_438(zero);
        } else {
            let offset = signed_to_double(used as i32, bias) as f32;
            DaFarBG::at(cursor as usize).set_unk_438((first_a - (step_a * offset as f64) as f32 as f64) as f32);
            DaFarBG::at(cursor as usize).set_unk_43c((first_b - (step_b * offset) as f64) as f32);
            used += 1;
        }
        if far_bg.unk_5eb() & (1 << (pair * 2 + 1)) as u8 == 0 {
            DaFarBG::at(cursor as usize).set_unk_448(zero);
            DaFarBG::at(cursor as usize).set_unk_444(zero);
        } else {
            let offset = signed_to_double(used as i32, bias) as f32;
            DaFarBG::at(cursor as usize).set_unk_444((first_a - (step_a * offset as f64) as f32 as f64) as f32);
            DaFarBG::at(cursor as usize).set_unk_448((first_b - (step_b * offset) as f64) as f32);
            used += 1;
        }
        cursor += 0x18;
    }
}

/// Re-binds every visible tile record and posts the closest one as a sound.
///
/// In plain English: one frame after the background becomes active, walk the
/// three visible grid groups, ask every tile record's model for the screen
/// position of both of its clips, apply the volcano effect to each clip while
/// remembering the clip closest to the projected scene centre, and post sound
/// event `0x2CD` at that closest position. On every later frame the same walk
/// only refreshes the per-clip bind byte through vtable slot `+0xB0`.
///
/// The collider object at `r13 - 0x5940` carries a "already armed" word at
/// `+0x30`: the body clears it and takes the first-frame path when it was
/// non-zero, and the refresh-only path when it was already zero.
///
/// # Original
/// - Ghidra: `FUN_80119240` at `0x80119240` (608 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80119240_FUN_80119240.c`
///
/// # Arguments
/// - `this`: course-background controller; reads `+0x4E4`, `+0x3C4..+0x430`
///   and `+0x5F4`/`+0x5F6`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Up to 54 virtual calls through [`da_far_bg_mdl_data_t_update_kazan_effect`] or
/// [`wm_volcano_effect_apply`], one collider word clear, and one
/// `0x8006A4B0` + `0x80198C30` sound post on the first frame.
///
/// # Safety
/// `this` must be live; the collider, the scene object read by
/// [`da_far_bg_get_screen_center_pos`] and the sound object at `r13 - 0x5920` must be non-null;
/// every non-null tile record must expose a readable vtable.
///
/// # Confidence
/// medium - the gate, the three loop bounds, the two vtable helpers, the
/// distance test and the sound post are literal. The exported record has no
/// declared argument and starts with `iVar9 = FUN_802dcd60()`; that address is
/// `__savegprlr_22`, which does not write `r3`, so the object is the incoming
/// `r3` and is modelled as `this`. The bytes at `+0x11` and `+0x14` are read as
/// the record's "exists"/"hit" flags because `0x80119C50` writes `+0x14`, and
/// `+0x5F4`/`+0x5F6` are the per-clip selector halfwords forwarded to
/// `0x80168230` (role inferred from the call shape).
pub unsafe fn da_far_bg_effect_execute(this: usize) {
    // observed: `(FUN_800b3b50(0xffffffff) == 0 && (r13-0x5986 & 0xF) == 0)
    // && *(int *)(this + 0x4E4) != 1` guards the whole body.
    if platform::call1(W100_FUN_800B3B50, 0xFFFF_FFFF) != 0
        || (platform::read_u8(W100_SDA_5986_INPUT) & 0xF) != 0
        || crate::game::layouts::DaFarBG::at(this as usize).unk_4e4() == 1
    {
        return;
    }

    let collider = platform::read_u32(SDA_5940_OBJECT) as usize;
    let refreshing = SSceneColliderS::at(collider as usize).armed() == 0;
    if !refreshing {
        SSceneColliderS::at(collider as usize).set_armed(0);
    }

    let mut centre = crate::platform::GuestLocal::new( [0f32; 2]);
    da_far_bg_get_screen_center_pos(centre.as_mut_ptr() as usize);

    // observed: the best position starts at the scene centre projected by
    // `0x80119140`, with `0.0` for Z, and the best distance at `1e6`.
    let mut best = crate::platform::GuestLocal::new( [0f32; 3]);
    best[0] = centre[0];
    best[1] = centre[1];
    best[2] = read_f32(W89_R2_5C1C_ZERO);
    let mut nearest = read_f32(W100_R2_5BB4_1E6) as f64;

    let mut group = 0;
    while group < 3 {
        let mut slot = 0;
        while slot < 9 {
            let record =
                crate::game::layouts::RecDaFarBgEffectExecuteThis::at(this as usize).unk_3c4(group).unk_3c4(slot) as usize;
            if record != 0 {
                let head = DaFarBGCMdlDataT::at(record).unk_0() as usize;
                if head != 0
                    && DaFarBGCMdlDataT::at(record as usize).flag_11() != 0
                    && DaFarBGCMdlDataT::at(record as usize).present() != 0
                {
                    let mut clip: i32 = 0;
                    while clip < 2 {
                        let mut position = crate::platform::GuestLocal::new( [0f32; 3]);
                        // observed: both branches ask `0x80168230` for the clip
                        // position with the per-clip halfword at `+0x5F4`.
                        hash_352_f1_be9_16_e42_fa3(
                            this as u32,
                            head as u32,
                            platform::read_u16(this + DaFarBG::OFFSET_UNK_5F4 + clip as usize * 2) as u32,
                            position.as_mut_ptr() as u32,
                        );
                        if refreshing {
                            if platform::read_u8(record + clip as usize + DaFarBGCMdlDataT::OFFSET_UNK_12) != 0 {
                                // observed: `FUN_801191e0` (slot `+0xB0`).
                                crate::platform::in_frame(0x8011_91E0, || da_far_bg_mdl_data_t_update_kazan_effect(record, position.as_mut_ptr() as u32, clip));
                            }
                        } else {
                            // observed: `FUN_80119180` (slot `+0xA0`, volcano).
                            wm_volcano_effect_apply(
                                record,
                                position.as_mut_ptr() as u32,
                                clip as usize,
                            );
                            let dx = (position[0] - centre[0]) as f64;
                            let dy = (position[1] - centre[1]) as f64;
                            // observed 0x8011938C: `ps_mul`, `ps_madd` (Z is 0) and
                            // `ps_sum0`: each square and the sum round to single.
                            let distance = platform::fadds(
                                platform::fmuls(dx, dx) as f64,
                                platform::fmuls(dy, dy) as f64,
                            ) as f64;
                            if distance < nearest {
                                best = position;
                                nearest = distance;
                            }
                        }
                        clip += 1;
                    }
                }
            }
            slot += 1;
        }
        group += 1;
    }

    if !refreshing {
        let mut record = crate::platform::GuestLocal::new( [0u8; 16]);
        platform::call2(
            FUN_8006A4B0,
            record.as_mut_ptr() as u32,
            best.as_ptr() as u32,
        );
        platform::call4(
            FUN_80198C30,
            platform::read_u32(SDA_5920_WORD),
            0x2CD,
            record.as_ptr() as u32,
            0,
        );
    }
}

/// Rebuilds the rail matrix at `+0x5FC` from the first non-empty grid cell of
/// the current column.
///
/// In plain English: look up the row of the current column in the grid at
/// `+0x3B8` (the class word `9` marks an empty cell, so it is the first cell
/// whose class is not `9`), store that row in `+0x5FA`, take the cell's X/Y
/// plus the `+0x480`/`+0x484` offsets and the `0x8011A100` base position, and
/// compose the rail matrix from the lift (`0x80116B10`), the depth
/// (`scene + 0x44`), the two rotation sources (`+0x498`/`+0x49C`) and the
/// `+0xDC`/`+0xE0` scale. `+0x5F0` selects the variant that drops the
/// horizontal cell term; a zero size class (`0x8011A1A0`) selects the short
/// fallback chain.
///
/// # Original
/// - Ghidra: `FUN_801194A0` at `0x801194A0` (1960 bytes)
/// - Evidence: `work/ghidra/main-gb/export/801194a0_FUN_801194a0.c`
///
/// # Arguments
/// - `this`: course-background controller; writes `+0x5FA` and the twelve
///   words of `+0x5FC`, reads `+0x3B8`, `+0x480`, `+0x484`, `+0x498`,
///   `+0x49C`, `+0x5EC`, `+0x5F0`, `+0x5F8` and `+0xDC`/`+0xE0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One halfword store, one `0x8011A100` base read, one `0x8011A1A0` size
/// query, and eight to eleven matrix builds/concatenations.
///
/// # Safety
/// `this + 0x3B8` must point at the full 66 x 34 grid and `+0x5FC` must be
/// writable for twelve floats.
///
/// # Confidence
/// high - the scan (including the `9` class test), the cell arithmetic, the
/// branch on `+0x5F0`, the size-class guard and every operand are literal.
/// The `0x801C0BD0` sites the export prints without floats were checked
/// against the listing (2026-12-01): `+0x5FC` gets `(p0, p1, p2)` of the
/// `r1+0x8C` probe (adjusted in the long chain), the two others `(-p0, -p1,
/// -p2)` and `(p0, p1, p2)` (`(0, p1, p2)` in the short chain), exactly as
/// below.
pub unsafe fn da_far_bg_calc_base_pos_and_mtx(this: usize) {
    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    let grid = crate::game::layouts::DaFarBG::at(this as usize).unk_3b8() as usize;
    let column = crate::game::layouts::DaFarBG::at(this as usize).unk_5f8() as u32;

    // observed: `iVar7 = 0x231` four-cell steps = 561 * 4 = 2244 = 66 * 34
    // cells; `pfVar4[3] != 1.26117e-44` is the class word compared as a float,
    // and that constant is bit pattern `9` (the empty-cell marker).
    let mut cell = grid;
    let mut index = 0u32;
    while index < 0x8C4 {
        if SFarBgCellS::at(cell as usize).class() != 9 && index % 0x42 == column {
            crate::game::layouts::DaFarBG::at(this as usize).set_unk_5fa((index / 0x42) as u16);
            break;
        }
        index += 1;
        cell += 0x10;
    }

    // observed: both terms are narrowed to `float` before use.
    let cell_x = (SFarBgCellS::at(cell).unk_0() as f64 + crate::game::layouts::DaFarBG::at(this as usize).unk_480() as f64) as f32;
    let cell_y = (SFarBgCellS::at(cell as usize).y() as f64 + crate::game::layouts::DaFarBG::at(this as usize).unk_484() as f64) as f32;
    let size = crate::platform::in_frame(0x8011_A1A0, || da_far_bg_get_zoom_magnif(this));

    // observed: `addi r3,r1,0x8C` / `bl 0x8011A100`: the original's own slot.
    // The address is taken here, in this body's frame, not inside `in_frame`.
    let mut probe = crate::platform::GuestLocal::at_frame_unwritten(0x8C, [0f32; 3]);
    let probe_at = probe.as_mut_ptr() as usize;
    crate::platform::in_frame(0x8011_A100, || da_far_bg_get_camera_pos(probe_at, this as u32));
    let depth = DBg::at(scene as usize).unk_44() as f64;

    let mut buffer = crate::platform::GuestLocal::new( [0f32; 12]);
    if (size.abs() as f32) <= read_f32(W94_R2_5BE8_EPS) {
        w114_translate(
            this + DaFarBG::OFFSET_UNK_5FC,
            probe[0] as f64,
            probe[1] as f64,
            probe[2] as f64,
        );
        w114_translate(
            buffer.as_mut_ptr() as usize,
            -(crate::game::layouts::DaFarBG::at(this as usize).unk_498() as f64),
            -(crate::game::layouts::DaFarBG::at(this as usize).unk_49c() as f64),
            0.0,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        call_f64_f64_f64_u32(
            W107_FUN_801C0C60,
            crate::game::layouts::DBaseActor::at(this as usize).scale().x() as f64,
            crate::game::layouts::DBaseActor::at(this as usize).scale().y() as f64,
            read_f32(W89_R2_5C20_ONE) as f64,
            buffer.as_mut_ptr() as u32,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        w114_translate(buffer.as_mut_ptr() as usize, 0.0, -da_far_bg_get_scroll_base_y(this), 0.0);
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        if da_far_bg_get_scroll_base_type(this) == 1 {
            w114_translate(buffer.as_mut_ptr() as usize, 0.0, depth, 0.0);
            w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        }
        w114_translate(
            buffer.as_mut_ptr() as usize,
            -(probe[0] as f64),
            -(probe[1] as f64),
            -(probe[2] as f64),
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        w114_translate(
            buffer.as_mut_ptr() as usize,
            0.0,
            probe[1] as f64,
            probe[2] as f64,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        w114_translate(
            buffer.as_mut_ptr() as usize,
            cell_x as f64,
            cell_y as f64,
            0.0,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
    } else {
        probe[2] = read_f32(W89_R2_5C1C_ZERO);
        probe[0] -= crate::game::layouts::DaFarBG::at(this as usize).unk_5ec();
        probe[1] -= read_f32(W89_R2_5C10_HALF) * DBg::at(scene as usize).unk_44();

        w114_translate(
            this + DaFarBG::OFFSET_UNK_5FC,
            probe[0] as f64,
            probe[1] as f64,
            probe[2] as f64,
        );
        w114_translate(buffer.as_mut_ptr() as usize, 0.0, -da_far_bg_get_scroll_base_y(this), 0.0);
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        if da_far_bg_get_scroll_base_type(this) == 1 {
            w114_translate(buffer.as_mut_ptr() as usize, 0.0, depth, 0.0);
            w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        }
        w114_translate(
            buffer.as_mut_ptr() as usize,
            -(crate::game::layouts::DaFarBG::at(this as usize).unk_498() as f64),
            -(crate::game::layouts::DaFarBG::at(this as usize).unk_49c() as f64),
            0.0,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);

        if crate::game::layouts::DaFarBG::at(this as usize).unk_5f0() == 0 {
            w114_translate(buffer.as_mut_ptr() as usize, cell_x as f64, 0.0, 0.0);
            w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        }

        w114_translate(buffer.as_mut_ptr() as usize, 0.0, da_far_bg_get_scroll_base_y(this), 0.0);
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        call_f64_f64_f64_u32(
            W107_FUN_801C0C60,
            crate::game::layouts::DBaseActor::at(this as usize).scale().x() as f64,
            crate::game::layouts::DBaseActor::at(this as usize).scale().y() as f64,
            read_f32(W89_R2_5C20_ONE) as f64,
            buffer.as_mut_ptr() as u32,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        w114_translate(buffer.as_mut_ptr() as usize, 0.0, -da_far_bg_get_scroll_base_y(this), 0.0);
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);

        w114_translate(
            buffer.as_mut_ptr() as usize,
            -(probe[0] as f64),
            -(probe[1] as f64),
            -(probe[2] as f64),
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
        w114_translate(
            buffer.as_mut_ptr() as usize,
            probe[0] as f64,
            probe[1] as f64,
            probe[2] as f64,
        );
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);

        if crate::game::layouts::DaFarBG::at(this as usize).unk_5f0() == 0 {
            w114_translate(buffer.as_mut_ptr() as usize, 0.0, cell_y as f64, 0.0);
        } else {
            w114_translate(
                buffer.as_mut_ptr() as usize,
                cell_x as f64,
                cell_y as f64,
                0.0,
            );
        }
        w114_concat(this + DaFarBG::OFFSET_UNK_5FC, buffer.as_mut_ptr() as usize);
    }
}

/// Marks every tile record that projects onto the screen and binds its
/// transform.
///
/// In plain English: clear the "on screen" byte at `+0x14` of all 27 class
/// records plus the extra `+0x430` record, then walk the whole 66 x 34 grid.
/// For each cell whose class is not `9`, build its matrix from `+0x5FC` with
/// the translation moved by the cell's distance from the current column
/// (`+0x5F8`) and row (`+0x5FA`), project each of the six clip slots enabled
/// by the per-class mask byte at `+0x5E8` into the screen rectangle, and on a
/// hit mark the next free record of that class and bind the matrix into it.
/// The extra record is used for column `1` of the class named by `+0x434`.
///
/// # Original
/// - Ghidra: `FUN_80119C50` at `0x80119C50` (1200 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80119c50_FUN_80119c50.c`
///
/// # Arguments
/// - `this`: course-background controller; reads `+0x3B8`, `+0x3C4..+0x434`,
///   `+0x5E8 + class`, `+0x5F8`, `+0x5FA` and `+0x5FC..+0x628`, writes the
///   `+0x14` byte of every tile record.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// 28 byte clears, up to 2244 grid-cell visits, up to 13464 rectangle tests,
/// and one matrix bind (three calls) per hit record.
///
/// # Safety
/// `this` must be live, every non-null record pointer in `+0x3C4..+0x430`
/// must be a writable tile record, the grid at `+0x3B8` must hold 2244 cells,
/// and the scene object at `r13 - 0x5880` must be live.
///
/// # Confidence
/// medium - every guard, offset, rectangle term and matrix call is literal.
/// The class word is read as an integer and `9` is the empty marker (the same
/// value the export prints as `1.26117e-44` in [`da_far_bg_calc_base_pos_and_mtx`]); the bytes at
/// `+0x11`, `+0x14` and `+0x10` are read as the record's "exists", "on screen"
/// and "inset" flags from their use here and in [`da_far_bg_effect_execute`]. The two
/// null-guards on the record pointers are host-safety additions: the export
/// dereferences `+0x3C4..+0x430` unconditionally because the constructor
/// always fills them.
pub unsafe fn da_far_bg_reserve_model(this: usize) {
    // observed: 27 record pointers at `+0x3C4 + n * 4`, then `+0x430`.
    let mut index = 0;
    while index < 27 {
        let record = crate::game::layouts::RecDaFarBgReserveModelThis::at(this as usize).unk_3c4(index) as usize;
        if record != 0 {
            DaFarBGCMdlDataT::at(record as usize).set_present(0);
        }
        index += 1;
    }
    let extra = crate::game::layouts::DaFarBG::at(this as usize).unk_430() as usize;
    if extra != 0 {
        DaFarBGCMdlDataT::at(extra as usize).set_present(0);
    }

    let scene = platform::read_u32(SDA_5880_PTR) as usize;
    // observed: rectangle B is `(scene+0x38, scene+0x3C - scene+0x44)` and
    // `(scene+0x38 + scene+0x40, scene+0x3C)`.
    let mut screen = crate::platform::GuestLocal::new( [0f32; 4]);
    screen[0] = DBg::at(scene as usize).unk_38();
    screen[1] = DBg::at(scene as usize).unk_3c() - DBg::at(scene as usize).unk_44();
    screen[2] = DBg::at(scene as usize).unk_38() + DBg::at(scene as usize).unk_40();
    screen[3] = DBg::at(scene as usize).unk_3c();

    let scale_x = crate::game::layouts::DBaseActor::at(this as usize).scale().x();
    let column_pitch = read_f32(W89_SDA_5388_WIDTH);
    let row_pitch = read_f32(W89_SDA_5380_HEIGHT);
    let half_cell_x = scale_x * read_f32(W89_SDA_5384_HALF_WIDTH);
    let half_cell_y = scale_x * read_f32(W89_SDA_537C_HALF_HEIGHT);
    let column = crate::game::layouts::DaFarBG::at(this as usize).unk_5f8() as i32;
    let row_base = crate::game::layouts::DaFarBG::at(this as usize).unk_5fa() as i32;
    let special = crate::game::layouts::DaFarBG::at(this as usize).unk_434() as i32;
    let grid = crate::game::layouts::DaFarBG::at(this as usize).unk_3b8() as usize;
    let mut next = [0i32; 3];

    let mut cell = grid;
    let mut row = 0i32;
    loop {
        let mut column_index = 0u32;
        while column_index < 0x42 {
            let class = SFarBgCellS::at(cell as usize).class() as i32;
            if class != 9 {
                let group = this + class as usize * 0x24;
                let mut record = SFarBgRowGroupS::at(group as usize).unk_3c4() as usize;
                if class == special && column_index == 1 {
                    record = crate::game::layouts::DaFarBG::at(this as usize).unk_430() as usize;
                }

                // observed: the twelve words of `+0x5FC` with the translation
                // X/Y replaced from the cell's column/row distance.
                let mut matrix = crate::platform::GuestLocal::new( [0f32; 12]);
                let mut word = 0;
                while word < 12 {
                    matrix[word] = crate::game::layouts::RecDaFarBgReserveModelThis::at(this as usize).unk_5fc(word);
                    word += 1;
                }
                matrix[3] = crate::game::layouts::DaFarBG::at(this as usize).unk_608()
                    + scale_x * (column_pitch * (column_index as i32 - column) as f32);
                matrix[7] = crate::game::layouts::DaFarBG::at(this as usize).unk_618()
                    - crate::game::layouts::DBaseActor::at(this as usize).scale().y() * (row_pitch * (row - row_base) as f32);

                let mask = platform::read_u8(this + class as usize + DaFarBG::OFFSET_UNK_5E8);
                let mut hit = false;
                let mut clip = 0;
                while clip < 6 {
                    if (1u32 << clip) & mask as u32 != 0 {
                        let mut corner = crate::platform::GuestLocal::new( [0f32; 3]);
                        da_far_bg_get_scroll_diff(corner.as_mut_ptr() as usize, this, clip);
                        let centre_x = matrix[3] + corner[0];
                        let centre_y = matrix[7] + corner[1];
                        let mut rect = crate::platform::GuestLocal::new( [0f32; 4]);
                        rect[0] = centre_x - half_cell_x;
                        rect[1] = centre_y - half_cell_y;
                        rect[2] = centre_x + half_cell_x;
                        rect[3] = centre_y + half_cell_y;
                        if DaFarBGCMdlDataT::at(record as usize).effect() != 0 {
                            rect[0] -= scale_x * column_pitch;
                        }
                        if DaFarBGCMdlDataT::at(record as usize).flag_10() != 0 {
                            rect[0] -= read_f32(W89_R2_5C10_HALF) * (scale_x * column_pitch);
                        }
                        // observed: `0x800B3100` is passed a first `f64`
                        // (`8.0`) that its body ignores, then four corner
                        // pointers; the translated callee takes four pointers.
                        if platform::call4(
                            W106_FUN_800B3100,
                            rect.as_ptr() as u32,
                            (rect.as_ptr() as usize + 8) as u32,
                            screen.as_ptr() as u32,
                            (screen.as_ptr() as usize + 8) as u32,
                        ) != 0
                        {
                            hit = true;
                            break;
                        }
                    }
                    clip += 1;
                }

                if hit {
                    if extra != 0 && record == extra {
                        DaFarBGCMdlDataT::at(extra as usize).set_present(1);
                    } else if (class as usize) < 3 {
                        let filled = next[class as usize];
                        if filled < 9 {
                            next[class as usize] = filled + 1;
                            let next_record = crate::game::layouts::RecDaFarBgReserveModelGroup::at(group as usize).unk_3c4(filled as usize) as usize;
                            DaFarBGCMdlDataT::at(next_record as usize).set_present(1);
                            record = next_record;
                        } else {
                            hit = false;
                        }
                    } else {
                        hit = false;
                    }
                }

                if hit {
                    // observed: the cell's Z word replaces the matrix Z
                    // translation, then the matrix is scaled by `1.0000012`
                    // and bound to the record.
                    matrix[11] = SFarBgCellS::at(cell as usize).extent();
                    let mut scaling = crate::platform::GuestLocal::new( [0f32; 12]);
                    let growth = read_f32(W100_R2_5BAC_EPS) as f64;
                    call_f64_f64_f64_u32(
                        W107_FUN_801C0C60,
                        growth,
                        growth,
                        read_f32(W89_R2_5C20_ONE) as f64,
                        scaling.as_mut_ptr() as u32,
                    );
                    w114_concat(matrix.as_ptr() as usize, scaling.as_ptr() as usize);
                    let model = DaFarBGCMdlDataT::at(record).unk_0();
                    platform::call2(FUN_8016A170, model, matrix.as_ptr() as u32);
                    let unit = (read_f32(W106_SDA_6380_ONE)
                        * read_f32(W106_SDA_6378_ONE)) as f64;
                    call_f64_f64_f64_u32(W114_FUN_8016A130, unit, unit, unit, model);
                    platform::call2(FUN_8016A1A0, model, 0);
                }
            }
            column_index += 1;
            cell += 0x10;
        }
        row += 1;
        if row > 0x21 {
            break;
        }
    }
}
