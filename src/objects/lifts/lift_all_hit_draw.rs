//! `daLiftAllHitDraw_c`: 5 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::stage::*;
use crate::game::layouts::{DaLiftAllHitDraw};
use crate::game::layouts::{DaLiftAllHitDrawBase, DaLiftAllHitDrawCell};
use crate::game::layouts::{FBase};
use crate::game::layouts::{DaLiftAllHitDrawPoint};


// ---------------------------------------------------------------------------
// 0x800BE340
// ---------------------------------------------------------------------------

/// Rebuilds the panel grid of one object inside a fresh instance block.
///
/// # Original
/// - Ghidra: `FUN_800be340` at `0x800BE340` (80 bytes)
/// - Symbol: `daLiftAllHitDraw_c::init( void )`
/// - Evidence: `work/ghidra/main-gb/export/800be340_FUN_800be340.c`
/// - observed: `FUN_800690c0(param_1, 0xffffffff, DAT_80377c48, 0, 0x20);`,
///   `FUN_800be000(param_1);` and `thunk_FUN_8016a8e0(param_1);`.
///
/// # Arguments
/// - `this`: panel object (the instance block starts at `+0`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One instance open, the grid build and one instance close.
///
/// # Safety
/// `this` must be a live panel object.
///
/// # Confidence
/// high - the tag, the grid call and the close are literal.
pub unsafe fn init_800be340(this: usize) {
    platform::call5(
        W88_INSTANCE_OPEN,
        this as u32,
        0xffff_ffff,
        platform::read_u32(W88_DAT_80377C48 as usize),
        0,
        0x20,
    );
    platform::call1(W88_PANEL_BUILD, this as u32);
    platform::call1(W88_INSTANCE_CLOSE, this as u32);
}

// ---------------------------------------------------------------------------
// 0x800BD7A0
// ---------------------------------------------------------------------------

/// Emits one row of lift cells at four y positions.
///
/// `top` becomes the negated x, `bottom` the y and `r2-0x690C` the z. Each row
/// writes four `(x, y, z)` triples with the x advanced by `r2-0x6908` per
/// step, binds an animation name through `0x80239F20`, registers the matrix
/// with [`W104_NODE_MATRIX`], attaches the cell with [`W104_NODE_BIND`] and
/// optionally sets the `0x8000` strip flag.
///
/// # Original
/// - Ghidra: `FUN_800bd7a0` at `0x800BD7A0` (452 bytes)
/// - Symbol: `daLiftAllHitDraw_c::toge_hline_texset( int, int, float, float )`
/// - Evidence: `work/ghidra/main-gb/export/800bd7a0_FUN_800bd7a0.c`
/// - observed: `dVar12 = -extraout_f1;`, the `r2-0x6908`/`r2-0x690C` loads, the
///   twelve `*(float *)(iVar11 + 0x6020...)` stores, `local_88[0] =
///   FUN_80239f20(iVar3 + 0x601c, unaff_r13 + -0x7a90);`, the two
///   `FUN_8000aa70`/`FUN_8000ae50` calls, the `+0x9028`/`+0x9228` writes and
///   the four `0x300`/`0x600`/`0x40`/`0x20` strides.
///
/// # Arguments
/// - `top`: x of the row origin (the `f1` double).
/// - `bottom`: y of the row (the `f2` double).
/// - `this`: lift object; `+0x9628` is the row count.
/// - `index`: column index.
/// - `mode`: when non-zero, marks the strip through `+0x9028`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `count` cell matrices, their draw nodes and the two flag arrays.
///
/// # Safety
/// `this` must own the full cell/node arrays for `+0x9628` rows.
///
/// # Confidence
/// medium - every store offset and stride is literal; the two `f64` parameters
/// and the packed `(this, index)` pair follow the register-save convention used
/// by [`d_hana_body_init_dush_frame`] and the other wave-100 lift helpers.
pub unsafe fn toge_hline_texset(top: f64, bottom: f64, this: usize, index: i32, mode: i32) {
    let neg_top = -top as f32;
    let step = read_f32(W104_F_6908);
    let z = read_u32(W104_F_690C);
    let bottom = bottom as f32;
    let mut upper = step + neg_top;
    let lower = bottom - step;
    let mut current = neg_top;
    let mut matrix_base = this + index as usize * 0x30;
    let mut node = this + 0x1c + index as usize * 0x60;
    let mut draw = this + 0x6020 + index as usize * 0x30;
    let mut flags = this + 0x9028 + index as usize * 2;
    let mut state = this + 0x9228 + index as usize * 4;
    let mut row = 0i32;
    // The row count is loaded again before every test.
    while row < DaLiftAllHitDraw::at(this).unk_9628() {
        let x0 = current;
        let x1 = upper;
        let x2 = upper;
        let x3 = current;
        let base = matrix_base + 0x6020;
        FBase::at(base as usize).set_id(x0.to_bits());
        DaLiftAllHitDrawBase::at(base as usize).set_unk_4(bottom);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_8(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_c(x1);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_10(bottom);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_14(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_18(x2);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_1c(lower);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_20(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_24(x3);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_28(lower);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_2c(z);
        let mut animation = crate::platform::GuestLocal::new( [0u32; 4]);
        animation[0] = platform::call2(W104_MODEL_ANM, (this + DaLiftAllHitDraw::OFFSET_UNK_601C) as u32, W104_S_SAMPLE_NAME as u32);
        platform::call5(
            W104_NODE_MATRIX,
            node as u32,
            animation.as_ptr() as u32,
            0x80,
            0xffff_ffff,
            this as u32,
        );
        platform::call2(W104_NODE_BIND, node as u32, draw as u32);
        if mode != 0 {
            write_u16(flags + FBase::OFFSET_ID, 0x8000);
        }
        current += step;
        upper += step;
        FBase::at(state).set_id(1);
        node += 0x600;
        draw += 0x300;
        flags += 0x20;
        state += 0x40;
        matrix_base += 0x300;
        row += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800BE000
// ---------------------------------------------------------------------------

/// Rebuilds the whole lift grid for the current variant.
///
/// The two flag arrays at `+0x9028` (`u16`, `0x200` bytes) and `+0x9228`
/// (`u32`, `0x400` bytes) are cleared, the variant's model is loaded through
/// `0x800DF180`, and the rows are emitted by [`toge_hline_texset`] and
/// [`hline_texset`]: one optional top row, one row per column, the final row and
/// one optional closing row.
///
/// # Original
/// - Ghidra: `FUN_800be000` at `0x800BE000` (832 bytes)
/// - Symbol: `daLiftAllHitDraw_c::texset( void )`
/// - Evidence: `work/ghidra/main-gb/export/800be000_FUN_800be000.c`
/// - observed: the eight-way unrolled `+0x9228`/`+0x9028` zeroing, the
///   `FUN_800df180(*(int *)(unaff_r13 + -0x5648) + 4, ...)` call, the
///   `*(int *)(param_1 + 0x962c) << 4` conversion, the `+0x9630` bits `8`/`4`,
///   `FUN_800bd7a0`/`FUN_800bd970` and the `+0x9628` row count.
///
/// # Arguments
/// - `this`: lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Clears both flag arrays, stores the model handle at `+0x601C` and rewrites
/// every cell matrix.
///
/// # Safety
/// `this` must own the full grid described at [`hline_texset`].
///
/// # Confidence
/// medium - every store, bit test and call is literal; the unrolled zeroing is
/// compacted into two flat loops and the per-strip `this/index/mode` triple of
/// `0x800BD970` is passed through [`call2_f64_3u32`].
pub unsafe fn texset(this: usize) {
    let mut index = 0usize;
    while index < 0x100 {
        crate::game::layouts::DaLiftAllHitDraw::at(this).set_arr_9228(index, 0);
        index += 1;
    }
    let mut index = 0usize;
    while index < 0x100 {
        crate::game::layouts::DaLiftAllHitDraw::at(this).set_arr_9028(index, 0);
        index += 1;
    }
    let archive = read_u32(G_ARC_MANAGER) as usize;
    let variant = DaLiftAllHitDraw::at(this).unk_9634() as usize;
    let model = platform::call3(
        0x800D_F180,
        (archive + 4) as u32,
        crate::game::layouts::W104LiftZenNamesRecord::at(W104_LIFT_ZEN_NAMES).entry(variant),
        crate::game::layouts::W104LiftZenBrresRecord::at(W104_LIFT_ZEN_BRRES).entry(variant),
    );
    DaLiftAllHitDraw::at(this).set_unk_601c(model);
    let flags = DaLiftAllHitDraw::at(this).unk_9630();
    let columns = DaLiftAllHitDraw::at(this).unk_962c();
    let x = read_f32(W104_F_690C) as f64;
    let mut y = (read_f32(W104_F_6910) * ((columns << 4) as f32)) as f64;
    if flags & 8 != 0 {
        y += read_f32(W104_F_6914) as f64;
        crate::platform::in_frame(0x800B_D7A0, || toge_hline_texset(x, y, this, 0, 0));
        y -= read_f32(W104_F_6914) as f64;
    }
    let mut slot = u32::from(flags & 8 != 0);
    call2_f64_3u32(0x800B_D970, x, y, this as u32, slot, 0);
    let gap = read_f32(W104_F_6908) as f64;
    y -= gap;
    let mut row = 0i32;
    while row < columns - 1 {
        slot += 1;
        call2_f64_3u32(0x800B_D970, x, y, this as u32, slot, 1);
        y -= gap;
        row += 1;
    }
    y += read_f32(W104_F_6900) as f64;
    slot += 1;
    call2_f64_3u32(0x800B_D970, x, y, this as u32, slot, 2);
    if flags & 4 != 0 {
        crate::platform::in_frame(0x800B_D7A0, || toge_hline_texset(
            x,
            y - read_f32(W104_F_6914) as f64,
            this,
            slot as i32 + 1,
            1,
        ));
    }
}

// ---------------------------------------------------------------------------
// 0x800BE390
// ---------------------------------------------------------------------------

/// Rebuilds the 16×16 cell matrices around one world point.
///
/// The point is biased by `+0x9020`/`+0x9024`, then every cell whose `+0x9228`
/// word is non-zero gets the same five matrix steps: translate to the point,
/// scale by `r2-0x6918`, translate to the cell offset, rotate by the `+0x9028`
/// angle, translate back, and finally install the matrix and its draw record.
///
/// # Original
/// - Ghidra: `FUN_800be390` at `0x800BE390` (436 bytes)
/// - Symbol: `daLiftAllHitDraw_c::move( mVec3_c& )`
/// - Evidence: `work/ghidra/main-gb/export/800be390_FUN_800be390.c`
/// - observed: `local_114 = *pfVar3 + *(float *)(iVar2 + 0x9020);`, the two
///   nested `0x10`-iteration loops, `if (*(int *)(iVar10 + 0x9228) != 0)`,
///   `FUN_801c0bd0`/`FUN_801c0c60`/`FUN_801c0540`/`FUN_8016eef0`, and the
///   `FUN_8016a170`/`FUN_8000ae50` pair with the `0x600`/`0x300` strides.
///
/// # Arguments
/// - `this`: lift object.
/// - `point`: three-float world position.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites the matrices of every enabled cell.
///
/// # Safety
/// `point` must hold three readable floats and `this` must own the full grid.
///
/// # Confidence
/// medium - the five matrix steps and all four strides are literal; the dead
/// `GQR0` prologue block is not reproduced, and the rotation helper is called as
/// `0x8016EEF0` exactly as the export shows.
pub unsafe fn da_lift_all_hit_draw_move(this: usize, point: usize) {
    let px = f32::from_bits(FBase::at(point).id()) + DaLiftAllHitDraw::at(this).unk_9020();
    let py = DaLiftAllHitDrawPoint::at(point).unk_4() + DaLiftAllHitDraw::at(this).unk_9024();
    let pz = DaLiftAllHitDrawPoint::at(point).unk_8();
    let bias = read_f32(W104_F_6914);
    let scale = read_f32(W104_F_6918);
    let z = read_f32(W104_F_690C);
    let mut row = 0usize;
    while row < 0x10 {
        let mut column = 0usize;
        while column < 0x10 {
            if read_u32(this + DaLiftAllHitDraw::OFFSET_UNK_9228 + row * 4 + column * 0x40) != 0 {
                let cell = this + DaLiftAllHitDraw::OFFSET_UNK_6020 + row * 0x30 + column * 0x300;
                let node = this + FBase::OFFSET_MANAGER + 12 + row * 0x60 + column * 0x600;
                let cell_x = f32::from_bits(FBase::at(cell).id());
                let cell_y = DaLiftAllHitDrawCell::at(cell as usize).unk_4();
                let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
                call3_f32_ptr(
                    W88_MATRIX_TRANSLATE,
                    px,
                    py,
                    pz,
                    matrix.as_mut_ptr() as u32,
                );
                let mut uniform = crate::platform::GuestLocal::new( [0u32; 12]);
                call3_f32_ptr(
                    W85_MTX_SCALE,
                    scale,
                    scale,
                    scale,
                    uniform.as_mut_ptr() as u32,
                );
                platform::call3(
                    W88_MATRIX_MUL,
                    matrix.as_mut_ptr() as u32,
                    uniform.as_ptr() as u32,
                    matrix.as_mut_ptr() as u32,
                );
                let mut to_cell = crate::platform::GuestLocal::new( [0u32; 12]);
                call3_f32_ptr(
                    W88_MATRIX_TRANSLATE,
                    bias + cell_x,
                    cell_y - bias,
                    z,
                    to_cell.as_mut_ptr() as u32,
                );
                platform::call3(
                    W88_MATRIX_MUL,
                    matrix.as_mut_ptr() as u32,
                    to_cell.as_ptr() as u32,
                    matrix.as_mut_ptr() as u32,
                );
                let mut angle = crate::platform::GuestLocal::new( [read_u16(this + DaLiftAllHitDraw::OFFSET_UNK_9028 + row * 2 + column * 0x20); 1]);
                platform::call2(
                    W29_MTX_ROTATE_C,
                    matrix.as_mut_ptr() as u32,
                    angle.as_mut_ptr() as u32,
                );
                let mut back = crate::platform::GuestLocal::new( [0u32; 12]);
                call3_f32_ptr(
                    W88_MATRIX_TRANSLATE,
                    -cell_x - bias,
                    -cell_y + bias,
                    z,
                    back.as_mut_ptr() as u32,
                );
                platform::call3(
                    W88_MATRIX_MUL,
                    matrix.as_mut_ptr() as u32,
                    back.as_ptr() as u32,
                    matrix.as_mut_ptr() as u32,
                );
                platform::call2(W29_MODEL_SET_MATRIX, node as u32, matrix.as_ptr() as u32);
                platform::call2(W104_NODE_BIND, node as u32, cell as u32);
            }
            column += 1;
        }
        row += 1;
    }
}

// ---------------------------------------------------------------------------
// 0x800BD970
// ---------------------------------------------------------------------------

/// Emits one two-layer strip of lift cells and their draw nodes.
///
/// The strip starts at `(-x, y)` and uses `r2-0x6908` as the row pitch and
/// `r2-0x690C` as the shared z word. `mode` selects the two-entry
/// `0x802F0DE8` offset pair and one of the four-entry `0x80316018` name groups.
/// When the lift's flags (`+0x9630`) carry bit 1 and the mode is not `2`, a
/// first row is written into the layer-0 cells; the main row follows in layer
/// `1`, one row per remaining column, then a final row advanced by
/// `r2-0x6900` (or the row pitch when `+0x9628` is one). Flag bit 0 adds one
/// closing row whose two size words carry `0xC000`.
///
/// # Original
/// - Ghidra: `FUN_800bd970` at `0x800BD970` (1680 bytes)
/// - Symbol: `daLiftAllHitDraw_c::hline_texset( int, int, float, float )`
/// - Evidence: `work/ghidra/main-gb/export/800bd970_FUN_800bd970.c`
/// - observed: `local_bc = param_2 - *(float *)(&DAT_802f0de8 + param_5 * 8)`,
///   the `+0x9630` bit `2` guard, the `+0x9628` count, the twelve-word
///   `+0x6020` groups with the `0x300` layer / `0x30` index strides,
///   `FUN_80239f20`/`FUN_8000aa70`/`FUN_8000ae50`, the `0x10000 - 0x6FD8`
///   halfword and `0x10000 - 0x6DD8` word writes, and the `0x802F0DE8` /
///   `&PTR_s_z_lift_A_80316018` tables.
///
/// # Arguments
/// - `x`: first `f64` register (`f1`); the export negates it as the origin.
/// - `y`: second `f64` register (`f2`); the row coordinate.
/// - `this`: lift object (`r3`), the `+0x9628`/`+0x9630` layout of
///   [`texset`].
/// - `index`: cell row (`r4`), the `0x30` stride inside a `0x300` layer.
/// - `mode`: strip mode (`0..3`), indexing both per-mode tables.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes up to `count + 3` rows of twelve floats, their `0x60`-byte nodes,
/// the `+0x9028` halfword and the `+0x9228` enable words.
///
/// # Safety
/// `this` must own the full grid for `index` and the row count, and `mode`
/// must be below the table lengths.
///
/// # Confidence
/// medium - every store offset, stride, guard and table read is literal; the
/// dead `GQR0` paired-single stores at the top are not reproduced (they write
/// only stack words nothing reads), and the `param_5` table index is read as
/// `mode` because it indexes four entries per strip exactly like the sibling
/// [`toge_hline_texset`].
pub unsafe fn hline_texset(x: f64, y: f64, this: usize, index: i32, mode: i32) {
    let x = x as f32;
    let y = y as f32;
    let neg_x = -x;
    let step = read_f32(W104_F_6908);
    let z = read_u32(W104_F_690C);
    let flags = DaLiftAllHitDraw::at(this).unk_9630();
    let count = DaLiftAllHitDraw::at(this).unk_9628();
    let index = index as usize;
    let mode = mode as usize;

    let mut upper = step + neg_x;
    let first_y = y - read_f32(W104_STRIP_OFFSETS + mode * 8);
    let bottom = y - step;
    let first_x = neg_x - step;
    let last_y = y - read_f32(W104_STRIP_OFFSETS + (mode * 2 + 1) * 4);
    let mut row_x = neg_x;
    let row_y = y;
    let row_y2 = y;
    let mut tail_x = neg_x;
    let mut closing_x = upper;
    let mut layer = 0usize;

    if flags & 2 == 0 || mode == 2 {
        if count == 1 {
            upper = read_f32(W111_F_6904) + neg_x;
            closing_x = upper;
        }
    } else {
        let base = this + index * 0x30;
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6020(first_x);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6024(first_y);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6028(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_602c(neg_x);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6030(first_y);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6034(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6038(neg_x);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_603c(last_y);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6040(z);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6044(first_x);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_6048(last_y);
        DaLiftAllHitDrawBase::at(base as usize).set_unk_604c(z);
        let mut animation = crate::platform::GuestLocal::new( [0u32; 4]);
        animation[0] = platform::call2(
            W104_MODEL_ANM,
            (this + DaLiftAllHitDraw::OFFSET_UNK_601C) as u32,
            W104_S_SAMPLE_NAME as u32,
        );
        let node = this + index * 0x60 + 0x1c;
        platform::call5(
            W104_NODE_MATRIX,
            node as u32,
            animation.as_ptr() as u32,
            0x80,
            0xffff_ffff,
            this as u32,
        );
        platform::call2(
            W104_NODE_BIND,
            node as u32,
            (this + DaLiftAllHitDraw::OFFSET_UNK_6020 + index * 0x30) as u32,
        );
        write_u16(this + DaLiftAllHitDraw::OFFSET_UNK_9028 + index * 2, 0x4000);
        write_u32(this + DaLiftAllHitDraw::OFFSET_UNK_9228 + index * 4, 1);
        layer = 1;
    }

    let cells = [
        row_x.to_bits(),
        row_y.to_bits(),
        z,
        upper.to_bits(),
        row_y2.to_bits(),
        z,
        closing_x.to_bits(),
        bottom.to_bits(),
        z,
        tail_x.to_bits(),
        bottom.to_bits(),
        z,
    ];
    w111_emit_lift_row(
        this,
        layer,
        index,
        cells,
        read_u32(W111_Z_LIFT_NAMES + mode * 16),
    );

    // observed: the row count and the flags are loaded again after the calls
    // (`0x800BDC2C`, `0x800BDD68`, `0x800BDEBC`).
    let mut layer_cursor = layer + 1;
    let count = DaLiftAllHitDraw::at(this).unk_9628();
    if count > 2 {
        let mut row = 0i32;
        while row < count - 2 {
            row_x += step;
            upper += step;
            closing_x += step;
            tail_x += step;
            if mode != 1 {
                let cells = [
                    row_x.to_bits(),
                    row_y.to_bits(),
                    z,
                    upper.to_bits(),
                    row_y2.to_bits(),
                    z,
                    closing_x.to_bits(),
                    bottom.to_bits(),
                    z,
                    tail_x.to_bits(),
                    bottom.to_bits(),
                    z,
                ];
                w111_emit_lift_row(
                    this,
                    layer_cursor,
                    index,
                    cells,
                    read_u32(W111_Z_LIFT_NAMES + mode * 16 + 4),
                );
                layer_cursor += 1;
            }
            row += 1;
        }
    }

    let final_step = if DaLiftAllHitDraw::at(this).unk_9628() == 1 {
        read_f32(W104_F_6900)
    } else {
        step
    };
    tail_x += final_step;
    closing_x += final_step;
    upper += final_step;
    row_x += final_step;
    let cells = [
        row_x.to_bits(),
        row_y.to_bits(),
        z,
        upper.to_bits(),
        row_y2.to_bits(),
        z,
        closing_x.to_bits(),
        bottom.to_bits(),
        z,
        tail_x.to_bits(),
        bottom.to_bits(),
        z,
    ];
    w111_emit_lift_row(
        this,
        layer_cursor,
        index,
        cells,
        read_u32(W111_Z_LIFT_NAMES + mode * 16 + 8),
    );

    if DaLiftAllHitDraw::at(this).unk_9630() & 1 != 0 && mode != 2 {
        let close_x = step + row_x;
        let close_y = step + upper;
        let close_tail = step + closing_x;
        let after_tail = step + tail_x;
        let cells = [
            close_x.to_bits(),
            first_y.to_bits(),
            z,
            close_y.to_bits(),
            first_y.to_bits(),
            z,
            close_tail.to_bits(),
            last_y.to_bits(),
            z,
            after_tail.to_bits(),
            last_y.to_bits(),
            z,
        ];
        w111_emit_lift_row(
            this,
            layer_cursor + 1,
            index,
            cells,
            W104_S_SAMPLE_NAME as u32,
        );
        write_u16(this + DaLiftAllHitDraw::OFFSET_UNK_9028 + (layer_cursor + 1) * 0x20 + index * 2, 0xc000);
        write_u32(this + DaLiftAllHitDraw::OFFSET_UNK_9228 + (layer_cursor + 1) * 0x40 + index * 4, 1);
    }
}
