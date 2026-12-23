//! `spline_c`: 2 functions.
//!
//! Moved from `src/game/stage.rs` (docs/LAYOUT.md); constants
//! and helpers they share are still there, `use`d below.

#![allow(unused_imports)]

use crate::game::layouts::{RecSplineConstruct, RecSplineConstructSource};
use crate::game::layouts::{SplinePoint};
use crate::game::layouts::Spline;
use crate::game::stage::*;


// ---------------------------------------------------------------------------
// 0x800CB0F0
// ---------------------------------------------------------------------------

/// Constructs the cave strip object with two scale floats and a source vector.
///
/// The vtable `0x803177E0` goes to `+0`, the three-word source vector to
/// `+8..+0x10`, and the two floats to `+0x64`/`+0x68`. The `0x10`-byte child is
/// allocated and built through `0x800E2AD0(child, 10, 8, 0)`; its handle is
/// stored at `+4` and the twenty fill words `+0x14..+0x60` are cleared with the
/// `r2-0x6738` zero.
///
/// # Original
/// - Ghidra: `FUN_800cb0f0` at `0x800CB0F0` (208 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb0f0_FUN_800cb0f0.c`
/// - observed: `*param_3 = &DAT_803177e0;`, the three `param_3[2..4] = param_4[0..2]`
///   copies, `param_3[0x19] = (float)param_1;` and `param_3[0x1a] =
///   (float)param_2;`, `iVar1 = FUN_802b9210(0x10);`,
///   `uVar2 = FUN_800e2ad0(iVar1,10,8,0);` and the twenty
///   `param_3[N] = uVar2;` stores.
///
/// # Arguments
/// - `first`: value stored at `+0x64`.
/// - `second`: value stored at `+0x68`.
/// - `this`: record to build.
/// - `source`: three-word source vector.
///
/// # Returns
/// `this`.
///
/// # Side effects
/// Allocates one child object and writes the record.
///
/// # Safety
/// `this` must be writable for `0x6C` bytes and `source` readable for twelve.
///
/// # Confidence
/// medium - every store and call is literal; the two float parameters are
/// printed as `double`, so they are reconstructed from the `f1`/`f2` slots.
pub unsafe fn spline_construct(first: f32, second: f32, this: usize, source: usize) -> usize {
    let source_view = RecSplineConstructSource::at(source);
    let spline = Spline::at(this);
    let point = spline.point_addr() as usize;
    let point_view = RecSplineConstruct::at(point);
    write_u32(this, W85_VT_803177E0 as u32);
    point_view.set_unk_0(source_view.unk_0());
    point_view.set_unk_4(source_view.unk_4());
    point_view.set_unk_8(source_view.unk_8());
    spline.set_unk_64(first);
    spline.set_unk_68(second);
    let child = platform::call1(W85_ALLOC_SMALL, 0x10);
    let built = if child != 0 {
        platform::call4(W85_CAVE_BUILD, child, 10, 8, 0)
    } else {
        0
    };
    spline.set_builder(built);
    let zero = read_u32(W85_F_6738);
    // observed: the twenty stores cover +0x14..+0x60 without a gap.
    for offset in (Spline::OFFSET_WORK..Spline::OFFSET_UNK_64).step_by(4) {
        Spline::at(this).set_unk_0_by_1(offset, zero);
    }
    this
}

// ---------------------------------------------------------------------------
// 0x800CB1C0
// ---------------------------------------------------------------------------

/// Re-draws the cave strip with a temporarily replaced `+0x10` float.
///
/// The old `+0x10` value is saved, the caller's value installed, the strip drawn
/// through `0x800CACB0(object + 4, object + 8, flag)`, and the old value
/// restored.
///
/// # Original
/// - Ghidra: `FUN_800cb1c0` at `0x800CB1C0` (84 bytes)
/// - Evidence: `work/ghidra/main-gb/export/800cb1c0_FUN_800cb1c0.c`
/// - observed: `dVar1 = (double)*(float *)(param_2 + 0x10);`,
///   `*(float *)(param_2 + 0x10) = (float)param_1;`,
///   `FUN_800cacb0(*(undefined4 *)(param_2 + 4),param_2 + 8,param_3);` and the
///   restore `*(float *)(param_2 + 0x10) = (float)dVar1;`.
///
/// # Arguments
/// - `value`: temporary `+0x10` float.
/// - `this`: cave strip object.
/// - `flag`: last argument of `0x800CACB0`.
///
/// # Returns
/// Nothing.
///
/// # Side effects
/// Writes `+0x10` twice and emits one strip draw.
///
/// # Safety
/// `this` must be readable/writable at `+0x10` and the child handle at `+4`
/// must be live.
///
/// # Confidence
/// medium - the save/draw/restore order is literal; the `GQR0` prologue is a
/// rounding-mode barrier with no effect on the visible body.
pub unsafe fn spline_draw(value: f32, this: usize, flag: u32) {
    let spline = Spline::at(this);
    let point = spline.point_addr() as usize;
    let point_view = SplinePoint::at(point);
    let saved = point_view.unk_8();
    point_view.set_unk_8(value);
    platform::call3(
        0x800C_ACB0,
        spline.builder(),
        spline.point_addr(),
        flag,
    );
    point_view.set_unk_8(saved);
}
