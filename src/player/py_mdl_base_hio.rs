//! `dPyMdlBase_HIO_c`: 4 functions.
//!
//! Moved from `src/game/player.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{ActUnk8005dc40ValuesView};
use crate::game::layouts::{DPyMdlBaseHIOC};
use crate::game::layouts::{DPyMdlBaseHIO};
use crate::game::player::*;


// ---------------------------------------------------------------------------
// 0x8005DBE0 - release `this` when `destroy` is positive
// ---------------------------------------------------------------------------

/// Returns `this` unchanged and, when it is non-null and `destroy` is positive,
/// releases it through the shared deallocator `0x802B9280`.
///
/// # Original
/// - Ghidra: `FUN_8005DBE0` at `0x8005DBE0` (64 bytes)
/// - Symbol: `dPyMdlBase_HIO_c::__dt()`
/// - Evidence: `work/ghidra/main-gb/export/8005dbe0_FUN_8005dbe0.c`
///
/// # Arguments
/// - `this`: track table object, or null.
/// - `destroy`: when positive, release `this`.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// May call `0x802B9280`.
///
/// # Safety
/// A non-null `this` must be a live object accepted by the deallocator.
///
/// # Confidence
/// high - the guard and tail call are explicit; the deallocator argument is
/// inferred from `r3`, as in `src/audio/seq.rs`.
pub unsafe fn d_py_mdl_base_hio_dtor(this: usize, destroy: i32) -> usize {
    if this != 0 && destroy > 0 {
        platform::call1(DEALLOC_802B9280, this as u32);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x8005DC40 - pick an f32 component by index
// ---------------------------------------------------------------------------

/// Selects one component of the four-float array at `values`.
///
/// Index `0` reads `values[1]`, `3` reads `values[2]`, `5` reads `values[3]`,
/// and every other index reads `values[0]`.
///
/// # Original
/// - Ghidra: `FUN_8005DC40` at `0x8005DC40` (60 bytes)
/// - Symbol: `dPyMdlBase_HIO_c::getValue(dPyModelData_s, unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005dc40_FUN_8005dc40.c`
///
/// # Arguments
/// - `context`: unused selector context (the original ignores `param_1`).
/// - `values`: pointer to at least four `f32` values.
/// - `index`: component selector (`0`, `3`, `5`, or the default).
///
/// # Returns
/// The selected `f32`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `values` must be readable for four floats.
///
/// # Confidence
/// medium - the index map and loads are exact; Ghidra models the result as
/// `double`, so the single-precision return is read from the `f1` ABI.
pub unsafe fn d_py_mdl_base_hio_get_value(context: usize, values: usize, index: i32) -> f32 {
    let _ = context;
    match index {
        3 => ActUnk8005dc40ValuesView::at(values).unk_8(),
        0 => ActUnk8005dc40ValuesView::at(values).unk_4(),
        5 => ActUnk8005dc40ValuesView::at(values).unk_c(),
        _ => read_f32(values),
    }
}

// ---------------------------------------------------------------------------
// 0x8005DC20 - clamp a selector to two
// ---------------------------------------------------------------------------

/// Returns `index` clamped to at most `2`.
///
/// # Original
/// - Ghidra: `FUN_8005DC20` at `0x8005DC20` (20 bytes)
/// - Symbol: `dPyMdlBase_HIO_c::changeHioType(unsigned char)`
/// - Evidence: `work/ghidra/main-gb/export/8005dc20_FUN_8005dc20.c`
///
/// # Arguments
/// - `_unused`: the export's first parameter; the body never reads it.
/// - `index`: selector to clamp.
///
/// # Returns
/// `min(index, 2)`.
///
/// # Side effects
/// None.
///
/// # Safety
/// None; the body is pure arithmetic.
///
/// # Confidence
/// high - the compare and the select are literal.
pub unsafe fn d_py_mdl_base_hio_change_hio_type(_unused: u32, index: u32) -> u32 {
    if index > 2 {
        2
    } else {
        index
    }
}

// ---------------------------------------------------------------------------
// 0x8005DB00 - build a frame record and seed its constant floats
// ---------------------------------------------------------------------------

/// Initialises one frame object: resets the `+0x28` sub-object, the three
/// `0x44`-byte entries at `+0x874`, the `+0x940` tail, then writes the two
/// enable bytes, the eight constant floats (`-1.0f`, `1.0f` and `0.6f`), the
/// `0xFF` byte at `+0x24` and finally rebuilds the three sub-records.
///
/// # Original
/// - Ghidra: `FUN_8005DB00` at `0x8005DB00` (220 bytes)
/// - Symbol: `dPyMdlBase_HIO_c::__ct()`
/// - Evidence: `work/ghidra/main-gb/export/8005db00_FUN_8005db00.c`
///
/// # Arguments
/// - `this`: frame object; `+0x940` is its last sub-object offset.
///
/// # Returns
/// `this`, unchanged.
///
/// # Side effects
/// Eleven field writes plus the five sub-object calls.
///
/// # Safety
/// `this` must be `0x940` writable bytes and the three callees must keep their
/// `(sub-object)` shape.
///
/// # Confidence
/// medium - the write order and every constant are literal; the two seed floats
/// are read from the image (`0x8042BA48`, `0x8042BA4C`, `0x8042BA50`), but the
/// sub-objects are known only by address.
pub unsafe fn d_py_mdl_base_hio_ctor(this: usize) -> usize {
    d_py_anm_main_hio_ctor(this + 0x28);
    let mut entry = this + 0x874;
    while entry < this + 0x940 {
        d_py_model_hio_ctor(entry);
        entry += 0x44;
    }
    d_yoshi_model_hio_ctor((this + 0x940) as u32);

    DPyMdlBaseHIOC::at(this).set_unk_0(1);
    DPyMdlBaseHIO::at(this).set_unk_1(1);
    DPyMdlBaseHIO::at(this).set_unk_4(W98_SEED_MINUS_ONE_8042BA48);
    DPyMdlBaseHIO::at(this).set_unk_8(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_c(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_10(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_14(W98_SEED_RATIO_8042BA50);
    DPyMdlBaseHIO::at(this).set_unk_18(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_1c(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_20(W98_SEED_ONE_8042BA4C);
    DPyMdlBaseHIO::at(this).set_unk_24(0xFF);

    d_py_anm_main_hio_reset_param(this + 0x28);
    let mut index = 0usize;
    while index < 3 {
        d_py_model_hio_reset_param(this + 0x874 + index * 0x44, index as u32);
        index += 1;
    }
    d_yoshi_model_hio_reset_param(this + 0x940);
    this
}
