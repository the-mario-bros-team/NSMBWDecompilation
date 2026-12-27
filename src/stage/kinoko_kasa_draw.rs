//! `dKinokoKasaDraw_c`: 3 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::SVtableObjectS;
use crate::game::layouts::{DKinokoKasaDraw};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800BC4C0
// ---------------------------------------------------------------------------

/// Draws the `+0x44` effect node with one scale vector.
///
/// The node is first filtered through the `0x802F8FF0` type record on its `+8`
/// vtable slot and nulled on a mismatch. A `0x38`-byte draw-list view is built
/// and submitted, then a scale matrix from `value` and the two `r2-0x6948`
/// components is handed to `0x8023CFA0`.
///
/// # Original
/// - Ghidra: `FUN_800bc4c0` at `0x800BC4C0` (212 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc4c0_FUN_800bc4c0.c`
/// - observed: `piVar3 = *(int **)(param_2 + 0x44);`, the
///   `local_88 = &DAT_802f8ff0;` / virtual `+8` test,
///   `FUN_8025c660(auStack_50,piVar3,0);`,
///   `local_84 = FUN_8025c470(auStack_50,0);`,
///   `FUN_801c0c60(param_1,[r2-0x6948],[r2-0x6948],auStack_80);` and
///   `FUN_8023cfa0(&local_84,0,auStack_80);`.
///
/// # Arguments
/// - `value`: first component of the scale vector.
/// - `this`: owner whose `+0x44` word is the effect node.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// One type test, one draw-list build and one matrix submit.
///
/// # Safety
/// `this + 0x44` must be readable and the node's `+8` slot callable.
///
/// # Confidence
/// medium - the calls and stores are literal; the frame sizes are inferred
/// from the stack locals.
pub unsafe fn d_kinoko_kasa_draw_middle_repeat_set(value: f32, this: usize) {
    let mut node = DKinokoKasaDraw::at(this).unk_44() as usize;
    let mut accepted = false;
    if node != 0 {
        let mut descriptor = crate::platform::GuestLocal::<u32>::new( W23_TYPE_DESC_B as u32);
        let vtable = SVtableObjectS::at(node as usize).vtable() as usize;
        if platform::call2(
            read_u32(vtable + 8) as usize,
            node as u32,
            (descriptor.as_mut_ptr() as *mut u32) as u32,
        ) != 0
        {
            accepted = true;
        }
    }
    if !accepted {
        node = 0;
    }
    let mut view = crate::platform::GuestLocal::new( [0u32; 14]);
    platform::call3(W88_DRAWLIST_BUILD, view.as_mut_ptr() as u32, node as u32, 0);
    let mut handle = crate::platform::GuestLocal::new( platform::call2(W88_DRAWLIST_SUBMIT, view.as_ptr() as u32, 0));
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 12]);
    let shared = read_f32(W100_F_6948);
    call3_f32_ptr(
        W100_MTX_SCALE,
        value,
        shared,
        shared,
        matrix.as_mut_ptr() as u32,
    );
    platform::call3(
        W100_MTX_SUBMIT,
        (handle.as_mut_ptr() as *mut u32) as u32,
        0,
        matrix.as_ptr() as u32,
    );
}

// ---------------------------------------------------------------------------
// 0x800BC5A0
// ---------------------------------------------------------------------------

/// Splits a length into the lift's two `0xC4`/`0xC8` half-extents.
///
/// The `+0xC0` base is multiplied by `first / second` and by
/// `-first - second`; the ratio is then handed to [`d_kinoko_kasa_draw_middle_repeat_set`].
///
/// # Original
/// - Ghidra: `FUN_800bc5a0` at `0x800BC5A0` (40 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc5a0_FUN_800bc5a0.c`
/// - observed: `*(float *)(param_3 + 0xc4) = (float)(... *(float)(param_1 /
///   param_2));`, the `+200` (`0xC8`) store with `-param_1 - param_2` and
///   `FUN_800bc4c0((double)(float)(param_1 / param_2));`.
///
/// # Arguments
/// - `first`: first length term.
/// - `second`: second length term.
/// - `this`: lift object.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0xC4` and `+0xC8` and calls [`d_kinoko_kasa_draw_middle_repeat_set`].
///
/// # Safety
/// `this + 0xC0..+0xC8` must be readable/writable.
///
/// # Confidence
/// medium - both products are literal; the call's `r3` argument is dropped by
/// the export, so the object pointer is passed explicitly as [`d_kinoko_kasa_draw_middle_repeat_set`]
/// requires.
pub unsafe fn d_kinoko_kasa_draw_calc_mid_half_width(first: f64, second: f64, this: usize) {
    let kinoko_kasa_draw = DKinokoKasaDraw::at(this);
    // observed 0x800BC5A0..0x800BC5C0: `fdivs` / `fmuls` / `fsubs` / `fmuls` are all
    // single-precision operations, not f64 rounded once at the store.
    let (first, second) = (first as f32, second as f32);
    let ratio = first / second;
    let base = kinoko_kasa_draw.unk_c0();
    kinoko_kasa_draw.set_unk_c4(base * ratio);
    kinoko_kasa_draw.set_unk_c8(base * (-first - second));
    crate::platform::guest_fn!(0x800B_C4C0usize, fn(u32, f32))(this as u32, ratio);
}

// ---------------------------------------------------------------------------
// 0x800BC6B0
// ---------------------------------------------------------------------------

/// Copies one matrix into three sibling sub-objects at three yaw angles.
///
/// `this+0xC8` is the yaw and `this+0xC0` the scale. The first copy is
/// translated by `(yaw, offset_y, r2-0x6944)`, the second by
/// `(r2-0x6944, offset_y, r2-0x6944)` and the third by
/// `(-yaw, offset_y, r2-0x6944)`; each copy is then multiplied by the source
/// matrix and installed with `0x8016A170`/`0x8016A130` before its vtable `+0x14`
/// slot runs.
///
/// # Original
/// - Ghidra: `FUN_800bc6b0` at `0x800BC6B0` (664 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800bc6b0_FUN_800bc6b0.c`
/// - observed: `dVar7 = (double)(float)piVar4[0x32];`, `dVar8 =
///   (double)(float)piVar4[0x30];`, the twelve `puVar5[...]` copies, the three
///   `FUN_801c0bd0` / `FUN_801c0540` / `FUN_8016a170` / `FUN_8016a130` groups,
///   the three `(**(code **)(*piVar4 + 0x14))(piVar4);` calls and
///   `FUN_802dcdc0();`.
///
/// # Arguments
/// - `offset_y`: the y translation of every copy (the caller's `f1`).
/// - `this`: owner of the three `0x40`-byte sub-objects.
/// - `source`: twelve-word matrix source.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Rewrites three sub-object matrices and runs their virtual `+0x14` method.
///
/// # Safety
/// `this+0xC0..+0xC8` must be readable, `source` must hold twelve readable
/// words and each sub-object must expose a readable vtable.
///
/// # Confidence
/// medium - the three groups are literal; `offset_y` is read from `extraout_f1`
/// in the export, which is the caller's own `f1` because the register-save
/// helper preserves the floating-point registers.
pub unsafe fn d_kinoko_kasa_draw_draw(offset_y: f32, this: usize, source: usize) {
    let kinoko_kasa_draw = DKinokoKasaDraw::at(this);
    let yaw = kinoko_kasa_draw.unk_c8();
    let scale = kinoko_kasa_draw.unk_c0();
    let zero = read_f32(W104_F_6944);
    // observed 0x800BC6EC: word 0 is loaded once (`r27`); every group copies
    // the source afresh (words 1..11 re-read) into its own stack matrix.
    let first = read_u32(source);
    for (offset, x) in [(0x00usize, yaw), (0x40, zero), (0x80, -yaw)] {
        let mut base = [0u32; 12];
        base[0] = first;
        for index in 1..12 {
            base[index] = crate::game::layouts::RecDKinokoKasaDrawDrawSource::at(source as usize).unk_0(index);
        }
        let mut matrix = crate::platform::GuestLocal::new( base);
        let mut translation = crate::platform::GuestLocal::new( [0u32; 12]);
        call3_f32_ptr(
            W88_MATRIX_TRANSLATE,
            x,
            offset_y,
            zero,
            translation.as_mut_ptr() as u32,
        );
        platform::call3(
            W88_MATRIX_MUL,
            matrix.as_mut_ptr() as u32,
            translation.as_ptr() as u32,
            matrix.as_mut_ptr() as u32,
        );
        let object = this + offset;
        platform::call2(W29_MODEL_SET_MATRIX, object as u32, matrix.as_ptr() as u32);
        let scale_x = if offset == 0x40 {
            kinoko_kasa_draw.unk_c4()
        } else {
            scale
        };
        call3_f32_ptr(
            W104_MODEL_SCALE,
            scale_x,
            scale,
            scale,
            object as u32,
        );
        call_vtable_slot1(object, 0x14);
    }
}
