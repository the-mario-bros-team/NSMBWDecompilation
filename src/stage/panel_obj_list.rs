//! `dPanelObjList_c`: 13 functions.
//!
//! Moved from `src/game/actor.rs`, `src/ui/hud.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

pub use from_actor::*;

/// The functions that came from `src/game/actor.rs`.
mod from_actor {
    use crate::game::layouts::DPanelObjList;
    use crate::game::actor::*;


/// Releases `this` when the pointer is non-null and `release` is positive.
///
/// Byte-identical to [`force_in_course_list_t_dtor`]; this third copy is emitted for the
/// translation unit that owns the scene-node registration pair.
///
/// # Original
/// - Ghidra: `FUN_800145F0` at `0x800145F0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800145f0_FUN_800145f0.c`
///
/// # Arguments
/// * `this` - object pointer, returned unchanged.
/// * `release` - signed release flag.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Calls `0x802B9280(this)` when both guards pass.
///
/// # Safety
/// A non-null `this` with positive `release` must be freeable.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_list_destruct(this: usize, release: i32) -> usize {
    if this != 0 && release > 0 {
        let _ = call1(FN_802B9280, this as u32);
    }
    this
}

/// Returns `1` when the byte at `this + 0x0B` is non-zero, else `0`.
///
/// # Original
/// - Ghidra: `FUN_80014640` at `0x80014640` (20 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014640_FUN_80014640.c`
///
/// # Arguments
/// * `this` - record with the flag byte at `+0x0B`.
///
/// # Returns
/// `0` or `1`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this + 0x0B` must be readable.
///
/// # Confidence
/// high - the original is `lbz; neg; srwi 31`.
pub unsafe fn d_panel_obj_list_is_change(this: usize) -> u32 {
    (DPanelObjList::at(this).unk_b() != 0) as u32
}

/// Stores a three-float position into `this + 0x0C..+0x14`.
///
/// The decompiler shows `double` arguments because the ELF import models the
/// PowerPC floating registers as doubles. The instructions store single
/// precision (`stfs`), so the Rust body takes `f32`.
///
/// # Original
/// - Ghidra: `FUN_800146B0` at `0x800146B0` (16 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800146b0_FUN_800146b0.c`
///
/// # Arguments
/// * `x`, `y`, `z` - position components; the original prototype places them
///   first, in `f1..f3`.
/// * `this` - record to update.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Three `f32` stores at `+0x0C`, `+0x10`, `+0x14`.
///
/// # Safety
/// `this` must be writable through `+0x17`.
///
/// # Confidence
/// high - the stores and offsets are explicit.
pub unsafe fn d_panel_obj_list_set_pos(x: f32, y: f32, z: f32, this: usize) {
    let panel_obj_list = DPanelObjList::at(this);
    panel_obj_list.set_unk_c(x);
    panel_obj_list.set_unk_10(y);
    panel_obj_list.set_unk_14(z);
}

/// Initialises one node record: state `2`, a float value, a `u16` id and a
/// cleared byte.
///
/// # Original
/// - Ghidra: `FUN_800146F0` at `0x800146F0` (28 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800146f0_FUN_800146f0.c`
///
/// # Arguments
/// * `value` - stored at `+0x18` (first source argument, `f1`).
/// * `this` - record to initialise.
/// * `id` - stored at `+0x1C` (third source argument, `r4`).
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Byte `+0x0A = 2`, `f32 +0x18`, `u16 +0x1C`, byte `+0x1E = 0`.
///
/// # Safety
/// `this` must be writable through `+0x1E`.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_list_set_scale_angle(value: f32, this: usize, id: u16) {
    let panel_obj_list = DPanelObjList::at(this);
    panel_obj_list.set_unk_a(2);
    panel_obj_list.set_unk_18(value);
    panel_obj_list.set_unk_1c(id);
    panel_obj_list.set_unk_1e(0);
}

/// Returns the state-scaled float at `+0x18` for states 1 and 2, otherwise
/// `1.0`.
///
/// # Original
/// - Ghidra: `FUN_80014710` at `0x80014710` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014710_FUN_80014710.c`
///
/// # Arguments
/// * `this` - record; its state byte is read through `0x800146C0`.
///
/// # Returns
/// `*(f32 *)(this + 0x18)` when the state is 1 or 2, else the SDA constant
/// `1.0` at `0x8042B184`.
///
/// # Side effects
/// Calls `0x800146C0`; reads one float.
///
/// # Safety
/// `this + 0x18` must be readable when the state selects the value.
///
/// # Confidence
/// high for the control flow; medium for the meaning of the three states.
pub unsafe fn d_panel_obj_list_get_scale(this: usize) -> f32 {
    // observed 0x80014720: call with r3 still `this`.
    let state = call1(FN_800146C0, this as u32) as u8;
    if state == 1 || state == 2 {
        // observed: `lfs f1, 0x18(r31)`.
        DPanelObjList::at(this).unk_18()
    } else {
        // observed: `lfs f1, -0x7EFC(r2)`.
        read_f32(SDA_ONE_F32)
    }
}

/// Converts the signed 16-bit angle at `+0x1C` to radians, or returns `0`.
///
/// The state comes from [`d_panel_obj_list_get_angle_s`]; only states 2 and 3 carry an angle.
/// The original converts via the `0x43300000` double trick and then multiplies
/// by `pi/32768` in single precision.
///
/// # Original
/// - Ghidra: `FUN_80014750` at `0x80014750` (72 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014750_FUN_80014750.c`
///
/// # Arguments
/// * `this` - record read by [`d_panel_obj_list_get_angle_s`].
///
/// # Returns
/// `(angle as f32) * 0.0000958738`, or `0.0` for the other states.
///
/// # Side effects
/// Calls `0x800147A0`; no writes.
///
/// # Safety
/// `this` must be acceptable to `0x800147A0`.
///
/// # Confidence
/// high - the conversion constant at `0x8042B188` is `pi/32768` and the final
/// multiply is `fmuls`.
pub unsafe fn d_panel_obj_list_get_angle_f(this: usize) -> f32 {
    // observed 0x80014758: `bl 0x800147a0` with r3 = this.
    let raw = crate::platform::in_frame(0x8001_47A0, || d_panel_obj_list_get_angle_s(this));
    // observed: `extsh` then `oris ...,0x8000`, the standard signed-int to
    // double bit pattern; the final scaling is single precision.
    let angle = raw as i16;
    (angle as f32) * read_f32(SDA_ANGLE_SCALE)
}

/// Returns the signed 16-bit angle at `+0x1C` for states 2 and 3, else `0`.
///
/// # Original
/// - Ghidra: `FUN_800147A0` at `0x800147A0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800147a0_FUN_800147a0.c`
///
/// # Arguments
/// * `this` - record with the state byte and the angle at `+0x1C`.
///
/// # Returns
/// Sign-extended `i16` angle, or `0`.
///
/// # Side effects
/// Calls `0x800146C0`.
///
/// # Safety
/// `this + 0x1C` must be readable when the state matches.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_list_get_angle_s(this: usize) -> i32 {
    let state = call1(FN_800146C0, this as u32) as u8;
    if state == 2 || state == 3 {
        // observed: `lha r3, 0x1C(r31)`.
        DPanelObjList::at(this).unk_1c() as i16 as i32
    } else {
        0
    }
}

/// Returns the byte at `+0x1E` for state 3, else `0`.
///
/// # Original
/// - Ghidra: `FUN_800147E0` at `0x800147E0` (64 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800147e0_FUN_800147e0.c`
///
/// # Arguments
/// * `this` - record with the state byte and the payload byte at `+0x1E`.
///
/// # Returns
/// The payload byte, or `0`.
///
/// # Side effects
/// Calls `0x800146C0`.
///
/// # Safety
/// `this + 0x1E` must be readable when the state is 3.
///
/// # Confidence
/// high.
pub unsafe fn d_panel_obj_list_get_parts(this: usize) -> u8 {
    let state = call1(FN_800146C0, this as u32) as u8;
    if state == 3 {
        DPanelObjList::at(this).unk_1e()
    } else {
        0
    }
}
}

pub use from_hud::*;

/// The functions that came from `src/ui/hud.rs`.
mod from_hud {
    use crate::game::layouts::DPanelObjList;
    use crate::ui::hud::*;


/// Reads the `u16` at `+0x08` of a record.
///
/// The accessor is called by the state queries in `crate::game::actor`; this
/// lane only records the load.
///
/// # Original
/// - Ghidra: `FUN_80014630` at `0x80014630` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014630_FUN_80014630.c`
///
/// # Arguments
/// - `this`: record.
///
/// # Returns
/// The `u16` field at `+0x08`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x08..this+0x0A` must be readable.
///
/// # Confidence
/// high - the single `lhz` is literal.
pub unsafe fn d_panel_obj_list_get_value(this: usize) -> u16 {
    DPanelObjList::at(this).unk_8()
}

/// Reads the `f32` at `+0x0C` of a record.
///
/// Ghidra prints the `lfs` through a `(double)` conversion, so the returned
/// value is the single-precision field promoted by the decompiler.
///
/// # Original
/// - Ghidra: `FUN_80014670` at `0x80014670` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014670_FUN_80014670.c`
///
/// # Arguments
/// - `this`: record.
///
/// # Returns
/// The `f32` field at `+0x0C`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x0C..this+0x10` must be readable.
///
/// # Confidence
/// high - the single `lfs` is literal; the field role is unknown.
pub unsafe fn d_panel_obj_list_get_pos_x(this: usize) -> f32 {
    DPanelObjList::at(this).unk_c()
}

/// Reads the `f32` at `+0x10` of a record.
///
/// # Original
/// - Ghidra: `FUN_80014680` at `0x80014680` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014680_FUN_80014680.c`
///
/// # Arguments
/// - `this`: record.
///
/// # Returns
/// The `f32` field at `+0x10`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x10..this+0x14` must be readable.
///
/// # Confidence
/// high - the single `lfs` is literal; the field role is unknown.
pub unsafe fn d_panel_obj_list_get_pos_y(this: usize) -> f32 {
    DPanelObjList::at(this).unk_10()
}

/// Reads the `f32` at `+0x14` of a record.
///
/// # Original
/// - Ghidra: `FUN_80014690` at `0x80014690` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/80014690_FUN_80014690.c`
///
/// # Arguments
/// - `this`: record.
///
/// # Returns
/// The `f32` field at `+0x14`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x14..this+0x18` must be readable.
///
/// # Confidence
/// high - the single `lfs` is literal; the field role is unknown.
pub unsafe fn d_panel_obj_list_get_pos_z(this: usize) -> f32 {
    DPanelObjList::at(this).unk_14()
}

/// Reads the `u8` at `+0x0A` of a record.
///
/// This is the record state byte used by `d_panel_obj_list_get_scale`, `d_panel_obj_list_get_angle_s` and
/// `d_panel_obj_list_get_parts` in `crate::game::actor`.
///
/// # Original
/// - Ghidra: `FUN_800146c0` at `0x800146C0` (8 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800146c0_FUN_800146c0.c`
///
/// # Arguments
/// - `this`: record.
///
/// # Returns
/// The state byte at `+0x0A`.
///
/// # Side effects
/// None.
///
/// # Safety
/// `this+0x0A` must be readable.
///
/// # Confidence
/// high - the single `lbz` is literal; the state role is inferred from its three
/// callers in `crate::game::actor`.
pub unsafe fn d_panel_obj_list_get_type(this: usize) -> u8 {
    DPanelObjList::at(this).unk_a()
}
}

