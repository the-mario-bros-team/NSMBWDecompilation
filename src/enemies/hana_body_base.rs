//! `dHanaBodyBase_c`: 4 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{DHanaBodyBase};
use crate::game::layouts::{DBaseActor};
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800B6BE0
// ---------------------------------------------------------------------------

/// Reports whether the `+0x90` block contains a value inside its `0x800` range.
///
/// The comparison is the export's sign-of-nonzero idiom: `(-r | r) >> 31`
/// yields `1` for any non-zero scan result.
///
/// # Original
/// - Ghidra: `FUN_800b6be0` at `0x800B6BE0` (56 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6be0_FUN_800b6be0.c`
/// - observed: `uVar1 = FUN_8015f4f0(param_1 + 0x90, 0, 0x800);` and
///   `return (-uVar1 | uVar1) >> 0x1f;`.
///
/// # Arguments
/// - `this`: object owning the block at `+0x90`.
///
/// # Returns
/// `1` when the scan finds a value, `0` otherwise.
///
/// # Side effects
/// One scan call.
///
/// # Safety
/// `this + 0x90` must be a valid block of `0x800` bytes.
///
/// # Confidence
/// high - the base, bounds and the sign idiom are literal.
pub unsafe fn d_hana_body_base_recover_proc(this: usize) -> u32 {
    let result = platform::call3(W88_BLOCK_SCAN, (this + 0x90) as u32, 0, 0x800);
    (result.wrapping_neg() | result) >> 0x1f
}

// ---------------------------------------------------------------------------
// 0x800B7A80
// ---------------------------------------------------------------------------

/// Ticks the `+8` sub-object and reports success.
///
/// # Original
/// - Ghidra: `FUN_800b7a80` at `0x800B7A80` (48 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b7a80_FUN_800b7a80.c`
/// - observed: `(**(code **)(*(int *)(param_1 + 8) + 0x1c))();` and
///   `return 0;`.
///
/// # Arguments
/// - `this`: owner of the sub-object at `+8`.
///
/// # Returns
/// `0` - the export's literal value.
///
/// # Side effects
/// One virtual call.
///
/// # Safety
/// `this + 8` must hold a live object and its vtable must have slot `+0x1C`.
///
/// # Confidence
/// medium - the slot and the sub-object base are literal, but the call prints
/// no receiver; `r3` is the sub-object itself.
pub unsafe fn d_hana_body_base_angry_proc(this: usize) -> u32 {
    // `lwzu r12,0x8(r3)`: the object is embedded at `+8`.
    let node = this + 8;
    let vtable = read_u32(node) as usize;
    platform::call1(read_u32(vtable + 0x1c) as usize, node as u32);
    0
}

// ---------------------------------------------------------------------------
// 0x800B6930
// ---------------------------------------------------------------------------

/// Resets the sprite orientation and refreshes the three ground-speed words.
///
/// # Original
/// - Ghidra: `FUN_800b6930` at `0x800B6930` (184 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6930_FUN_800b6930.c`
/// - observed: `sVar2 = FUN_801611c0();`, the `sVar2 + -0x8000` store to
///   `+0x8e`, the two `undefined2` clears at `+0x8c`/`+0x90`, and the three
///   `fVar1 * (a + b)` stores at `+0x80..+0x88`.
///
/// # Arguments
/// - `this`: input record; `+0xAC..+0xC0` are the two speed triples.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x8C`, `+0x8E`, `+0x90` and `+0x80..+0x88`; calls `0x801611C0`.
///
/// # Safety
/// `this` must be a live input record.
///
/// # Confidence
/// high - the call, the offset `-0x8000` and the three sums are literal.
pub unsafe fn d_hana_body_base_calc_pos_angle(this: usize) {
    // `cM::atan2s(+0xB8 - +0xAC, +0xC0 - +0xB4)` in `f1`/`f2`.
    let dx = DBaseActor::at(this).prev_pos().x() - DBaseActor::at(this).pos().x();
    let dz = DBaseActor::at(this).prev_pos().z() - DBaseActor::at(this).pos().z();
    let atan2s = crate::platform::guest_fn!(0x8016_11C0usize, fn(f64, f64) -> u32);
    let heading = atan2s(dx as f64, dz as f64) as u16;
    let scale = read_f32(W94_F_SPEED_SCALE);
    DHanaBodyBase::at(this).angle().set_y((heading.wrapping_sub(0x8000)) as i16);
    DHanaBodyBase::at(this).angle().set_x(0);
    DHanaBodyBase::at(this).angle().set_z(0);
    DHanaBodyBase::at(this).pos().set_x(scale * (DBaseActor::at(this).pos().x() + DBaseActor::at(this).prev_pos().x()));
    DHanaBodyBase::at(this).pos().set_y(scale * (DBaseActor::at(this).pos().y() + DBaseActor::at(this).prev_pos().y()));
    DHanaBodyBase::at(this).pos().set_z(scale * (DBaseActor::at(this).pos().z() + DBaseActor::at(this).prev_pos().z()));
}

// ---------------------------------------------------------------------------
// 0x800B6830
// ---------------------------------------------------------------------------

/// Places one lift cell: builds its matrix and stores three position words.
///
/// A rotation matrix is built from the three floats at `position`, rotated by
/// the second of the three `u16` angles at `angles`, and two translation
/// vectors are written into the object's `+0xAC` and `+0xB8` slots. The raw
/// position and angles are then copied to `+0x80..+0x90`.
///
/// # Original
/// - Ghidra: `FUN_800b6830` at `0x800B6830` (252 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800b6830_FUN_800b6830.c`
/// - observed: `FUN_801c0bd0(*param_3,param_3[1],param_3[2],auStack_58);`,
///   `local_78[0] = param_4[1]; FUN_8016edd0(auStack_58,local_78);`, the two
///   `local_60 = [r2-0x6aa0] * param_1` / `local_6c = [r2-0x6a9c] * param_1`
///   vectors, the two `FUN_801c1160(...,param_2+0xac/0xb8)` calls and the six
///   `+0x80..+0x90` stores.
///
/// # Arguments
/// - `scale`: `double` (single-precision in the original) height multiplier.
/// - `this`: lift object; `+0xAC` and `+0xB8` receive the two vectors.
/// - `position`: three readable floats.
/// - `angles`: three readable `u16` angles.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes two vectors, six position/angle fields and three stack matrices.
///
/// # Safety
/// `this`, `position` and `angles` must be readable/writable as described.
///
/// # Confidence
/// medium - every store and call is literal; the two `r2` words at `-0x6AB4`
/// are passed through as raw words because the export does not name them.
pub unsafe fn d_hana_body_base_set_pos_angle(scale: f64, this: usize, position: usize, angles: usize) {
    let mut matrix = crate::platform::GuestLocal::new( [0u32; 15]);
    call3_f32_ptr(
        W100_MTX_TRANSLATE,
        read_f32(position),
        read_f32(position + 4),
        read_f32(position + 8),
        matrix.as_mut_ptr() as u32,
    );
    let mut angle = crate::platform::GuestLocal::new( [0u16; 2]);
    angle[0] = read_u16(angles + 2);
    platform::call2(
        W100_MTX_ROTATE,
        matrix.as_mut_ptr() as u32,
        angle.as_ptr() as u32,
    );
    let zero = read_u32(SDA2_BASE - 0x6AB4);
    let mut first = crate::platform::GuestLocal::new( [
        zero,
        zero,
        ((read_f32(SDA2_BASE - 0x6AA0) as f64 * scale) as f32).to_bits(),
    ]);
    platform::call3(
        W100_MTX_VEC,
        matrix.as_mut_ptr() as u32,
        first.as_mut_ptr() as u32,
        (this + 0xAC) as u32,
    );
    let mut second = crate::platform::GuestLocal::new( [
        zero,
        zero,
        ((read_f32(SDA2_BASE - 0x6A9C) as f64 * scale) as f32).to_bits(),
    ]);
    platform::call3(
        W100_MTX_VEC,
        matrix.as_ptr() as u32,
        second.as_mut_ptr() as u32,
        (this + 0xB8) as u32,
    );
    // observed: the raw position and angles are copied last.
    DHanaBodyBase::at(this).pos().set_x(read_f32(position));
    DHanaBodyBase::at(this).pos().set_y(read_f32(position + 4));
    DHanaBodyBase::at(this).pos().set_z(read_f32(position + 8));
    DHanaBodyBase::at(this).angle().set_x((read_u16(angles)) as i16);
    DHanaBodyBase::at(this).angle().set_y((read_u16(angles + 2)) as i16);
    DHanaBodyBase::at(this).angle().set_z((read_u16(angles + 4)) as i16);
}
